//! The declared types of the members a template reads, as far as the
//! declarations tell: what the code generator needs to know before Dart infers
//! the types of the code it generates.

use std::sync::Arc;

use crate::metadata::is_framework_library;
use crate::names::{mentions, parse_type_parameters, split_type_arguments, split_type_name, trim};
use crate::program::{ClassRef, DeclarationKind, Library, Program};
use crate::scanner::{ClassInfo, ConstExpr, DirectiveKind, ExprKind, MethodKind};

/// A type as written in the source of `unit`.
#[derive(Clone)]
pub(crate) struct SourceType {
    pub text: String,
    pub unit: Arc<Library>,
}

impl SourceType {
    pub fn new(text: impl Into<String>, unit: &Arc<Library>) -> Self {
        SourceType {
            text: text.into(),
            unit: Arc::clone(unit),
        }
    }

    /// The class that the type names, without its prefix and type arguments.
    pub fn name(&self) -> &str {
        split_type_name(&self.text).1
    }

    fn arguments(&self) -> Vec<&str> {
        let mut t = trim(&self.text);
        if let Some(s) = t.strip_suffix('?') {
            t = s.trim_end_matches(crate::names::is_trimmed);
        }
        match (t.find('<'), t.strip_suffix('>')) {
            (Some(lt), Some(body)) => split_type_arguments(&body[lt + 1..]),
            _ => Vec::new(),
        }
    }

    pub fn argument(&self, index: usize) -> Option<SourceType> {
        let text = self.arguments().get(index)?.to_string();
        Some(SourceType::new(text, &self.unit))
    }

    pub fn argument_count(&self) -> usize {
        self.arguments().len()
    }

    pub fn is_writable_signal(&self) -> bool {
        matches!(self.name(), "WritableSignal" | "ModelSignal")
    }

    pub fn is_signal(&self) -> bool {
        self.is_writable_signal()
            || matches!(
                self.name(),
                "Signal" | "InputSignal" | "InputSignalWithTransform"
            )
    }

    /// The type of the elements of an iterable.
    pub fn element(&self) -> Option<SourceType> {
        match self.name() {
            "List" | "Iterable" | "Set" | "QueryList" | "Queue" => self.argument(0),
            _ => None,
        }
    }
}

/// A member of a class.
#[derive(Clone)]
pub(crate) struct MemberType {
    /// The type of the property, or the return type of the method. `None` when
    /// the declaration does not tell.
    pub ty: Option<SourceType>,
    pub is_method: bool,
    /// Whether the property has no setter.
    pub is_read_only: bool,
}

/// The function `callee` that initializes a member of a class of `lib`, without
/// the import prefix of a function of the framework: `ng.input.required` is
/// `input.required`.
pub(crate) fn initializer_callee_of(
    program: &Program,
    lib: &Arc<Library>,
    callee: String,
) -> String {
    let Some((prefix, rest)) = callee.split_once('.').filter(|(p, _)| !p.is_empty()) else {
        return callee;
    };
    let is_prefix = lib
        .owner()
        .info
        .directives
        .iter()
        .any(|d| d.kind == DirectiveKind::Import && d.prefix.as_deref() == Some(prefix));
    if !is_prefix {
        return callee;
    }
    let name = rest.split('.').next().unwrap_or("");
    match program.resolve(lib, name, Some(prefix)) {
        Ok(Some(d)) if is_framework_library(&d.library.uri) => rest.to_string(),
        _ => callee,
    }
}

/// `type`, unless it mentions a type parameter of `c`.
fn known(c: &ClassInfo, ty: Option<SourceType>) -> Option<SourceType> {
    let ty = ty?;
    let parameters = parse_type_parameters(c.type_parameters.as_deref()).unwrap_or_default();
    let names: Vec<&str> = parameters.iter().map(|p| p.name.as_str()).collect();
    (!mentions(&ty.text, &names)).then_some(ty)
}

/// The class that `ty`, written in `unit`, names.
fn class_of(program: &Program, unit: &Arc<Library>, ty: &str) -> Option<(Arc<Library>, ClassRef)> {
    let (prefix, name) = split_type_name(ty);
    let declaration = program.resolve(unit, name, prefix).ok()??;
    Some((declaration.library, declaration.class?))
}

/// The instance member `name` of the class that `ty` names. `None` when it is
/// not known.
pub(crate) fn member_of_type(program: &Program, ty: &SourceType, name: &str) -> Option<MemberType> {
    let (library, class) = class_of(program, &ty.unit, &ty.text)?;
    member_of(program, &library, &class, name)
}

/// The instance member `name` of `class`, whose types are written in `unit`.
pub(crate) fn member_of(
    program: &Program,
    unit: &Arc<Library>,
    class: &ClassRef,
    name: &str,
) -> Option<MemberType> {
    let mut hierarchy = Vec::new();
    let complete = linearize(program, unit, class, &mut hierarchy);
    let mut found: Option<MemberType> = None;
    let mut writable = !complete;
    for (unit, class) in &hierarchy {
        let info = class.info();
        for f in info
            .fields
            .iter()
            .filter(|f| f.name == name && !f.is_static)
        {
            if !f.is_final || f.is_late && f.initializer_range.is_none() {
                writable = true;
            }
            if found.is_none() {
                let ty = match &f.ty {
                    Some(ty) => Some(SourceType::new(ty, unit)),
                    None => inferred(program, unit, f.initializer.as_ref()),
                };
                found = Some(MemberType {
                    ty: known(info, ty),
                    is_method: false,
                    is_read_only: false,
                });
            }
        }
        for m in info
            .methods
            .iter()
            .filter(|m| m.name == name && !m.is_static)
        {
            if m.kind == MethodKind::Setter {
                writable = true;
            } else if found.is_none() {
                let ty = m.return_type.as_ref().map(|t| SourceType::new(t, unit));
                found = Some(MemberType {
                    ty: known(info, ty),
                    is_method: m.kind == MethodKind::Method,
                    is_read_only: false,
                });
            }
        }
    }
    found.map(|m| MemberType {
        is_read_only: !writable,
        ..m
    })
}

/// Lists `class` and its supertypes, the most derived ones first. Returns
/// whether all of them are known.
fn linearize(
    program: &Program,
    unit: &Arc<Library>,
    class: &ClassRef,
    out: &mut Vec<(Arc<Library>, ClassRef)>,
) -> bool {
    if out.iter().any(|(_, c)| c.same(class)) {
        return true;
    }
    out.push((Arc::clone(unit), class.clone()));
    let info = class.info();
    let mut complete = true;
    for t in info
        .mixins
        .iter()
        .rev()
        .chain(&info.superclass)
        .chain(&info.interfaces)
        .chain(&info.on_types)
    {
        complete = match class_of(program, unit, t) {
            Some((library, class)) => linearize(program, &library, &class, out) && complete,
            None => false,
        };
    }
    complete
}

/// The type of a member initialized with `e`.
fn inferred(program: &Program, unit: &Arc<Library>, e: Option<&ConstExpr>) -> Option<SourceType> {
    let e = match &e?.kind {
        ExprKind::Instantiation(i) => i,
        ExprKind::List(elements, argument) => {
            if let Some(argument) = argument {
                let body = argument.strip_prefix('<').and_then(|a| a.strip_suffix('>'));
                let body = body.unwrap_or(argument);
                return Some(SourceType::new(format!("List<{body}>"), unit));
            }
            let element = inferred(program, unit, elements.first())?;
            return Some(SourceType::new(
                format!("List<{}>", element.text),
                &element.unit,
            ));
        }
        _ => return None,
    };
    let arguments = e.type_arguments.as_deref().unwrap_or("");
    let first = e.arguments.positional.first();
    let name = e.callee();
    let callee = initializer_callee_of(program, unit, name.clone());
    match callee.as_str() {
        "signal" | "linkedSignal" | "model" | "model.required" => {
            if !arguments.is_empty() {
                return Some(SourceType::new(format!("WritableSignal{arguments}"), unit));
            }
            let value = if callee == "linkedSignal" {
                None
            } else {
                inferred(program, unit, first)
            };
            return Some(match value {
                None => SourceType::new("WritableSignal", unit),
                Some(v) => SourceType::new(format!("WritableSignal<{}>", v.text), &v.unit),
            });
        }
        "computed" | "input" | "input.required" => {
            return Some(SourceType::new(format!("Signal{arguments}"), unit));
        }
        "inject" => {
            if let Some(ty) = arguments
                .strip_prefix('<')
                .and_then(|a| a.strip_suffix('>'))
            {
                return Some(SourceType::new(ty, unit));
            }
            let first = first?;
            let is_name = matches!(
                first.kind,
                ExprKind::Identifier { .. } | ExprKind::PropertyAccess { .. }
            );
            let text = unit.source.get(first.offset..first.end)?;
            return is_name.then(|| SourceType::new(text, unit));
        }
        _ => {}
    }
    if class_of(program, unit, &name).is_some() {
        return Some(SourceType::new(format!("{name}{arguments}"), unit));
    }
    // `Foo.named()`.
    if let Some((class, _)) = name.rsplit_once('.')
        && class_of(program, unit, class).is_some()
    {
        return Some(SourceType::new(format!("{class}{arguments}"), unit));
    }
    return_type(program, unit, &name)
}

fn return_type(program: &Program, unit: &Arc<Library>, callee: &str) -> Option<SourceType> {
    let (prefix, name) = split_type_name(callee);
    let declaration = program.resolve(unit, name, prefix).ok()??;
    if declaration.kind != DeclarationKind::Function {
        return None;
    }
    function_return_type(program, &declaration.library, name)
        .map(|(ty, unit)| SourceType { text: ty, unit })
}

/// The declared return type of the function `name` of `library`, unless it has
/// type parameters, and the file that declares it.
pub(crate) fn function_return_type(
    program: &Program,
    library: &Arc<Library>,
    name: &str,
) -> Option<(String, Arc<Library>)> {
    let units = std::iter::once(Arc::clone(library)).chain(program.parts_of(library));
    for unit in units {
        let function = unit
            .info
            .functions
            .iter()
            .find(|f| f.name == name && f.kind == MethodKind::Method);
        if let Some(f) = function {
            let ty = f.return_type.clone()?;
            return f.type_parameters.is_none().then_some((ty, unit));
        }
    }
    None
}
