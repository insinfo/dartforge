//! The compile-time errors of the VM's front end for classes marked with
//! `@pragma('vm:deeply-immutable')`, whose instances isolates share without a
//! copy: `DeeplyImmutableValidator` of the SDK 3.6.2, which `dart run` and
//! `dart compile exe` run. The analyzer and dart2js do not have them.

use dartforge_analysis::rejection::CompileError;
use dartforge_elements::model::{
    ClassId, ClassKind, Element, FunctionRef, Program, TypeParameterElement, UnitId, VariableRef,
};
use dartforge_frontend::ast::{self, DeclKind, MemberKind, Name, TypeKind, TypedefKind};
use dartforge_intern::{Interner, SymbolId};
use dartforge_types::{Type, TypeId, TypeTable, resolve::OutlineTypes};
use std::collections::{HashMap, HashSet};

const SUBTYPE: &str = "Subtypes of deeply immutable classes must be deeply immutable.";
const SUPERTYPE: &str = "The super type of deeply immutable classes must be deeply immutable.";
const FINAL_OR_SEALED: &str = "Deeply immutable classes must be final or sealed.";
const FIELD_MODIFIERS: &str =
    "Deeply immutable classes must only have final non-late instance fields.";
const FIELD_TYPE: &str = "Deeply immutable classes must only have deeply immutable instance \
     fields. Deeply immutable types include 'int', 'double', 'bool', 'String', 'Pointer', \
     'Float32x4', 'Float64x2', 'Int32x4', and classes annotated with \
     `@pragma('vm:deeply-immutable')`.";

/// The classes of the SDK that have the annotation in the VM.
const SDK_CLASSES: &[(&str, &[&str])] = &[
    (
        "dart:core",
        &["Null", "String", "bool", "double", "int", "num"],
    ),
    ("dart:ffi", &["Pointer"]),
    ("dart:typed_data", &["Float32x4", "Float64x2", "Int32x4"]),
];

struct Validator<'a> {
    program: &'a Program,
    names: &'a Interner,
    table: &'a TypeTable,
    outline: &'a OutlineTypes,
    marked: HashSet<ClassId>,
}

/// For the type parameters in scope, by name: is the parameter `Never` or
/// `Never?`? (The parameter of a class stands for its bound.)
type Scope = HashMap<SymbolId, bool>;

/// The deepest chain of aliases or of superinterfaces that is followed; a
/// longer one is a cycle, which the front end has refused already.
const MAX_DEPTH: u32 = 64;

/// The errors of the program's own classes, in the order of their declarations.
///
/// `annotations` are the annotations of the pragma, by unit and offset
/// (`WeakReferences::deeply_immutable`). Without one there is nothing to
/// check: the marked classes of the SDK have no subclasses in a program.
pub(crate) fn errors(
    program: &Program,
    names: &Interner,
    table: &TypeTable,
    outline: &OutlineTypes,
    annotations: &[(UnitId, usize)],
) -> Vec<CompileError> {
    if annotations.is_empty() {
        return Vec::new();
    }
    let marked = (0..program.classes.len())
        .map(|i| ClassId(i as u32))
        .filter(|&c| {
            program.class(c).decl.is_some_and(|d| {
                (program.unit(d.unit).ast.decl(d.decl).metadata.iter())
                    .any(|m| annotations.contains(&(d.unit, m.span.start)))
            })
        })
        .collect();
    let v = Validator {
        program,
        names,
        table,
        outline,
        marked,
    };
    let mut found = Vec::new();
    for (i, class) in program.classes.iter().enumerate() {
        if !program.library(class.library).is_sdk {
            v.class(ClassId(i as u32), &mut found);
        }
    }
    found
}

impl Validator<'_> {
    fn is_marked(&self, c: ClassId) -> bool {
        let class = self.program.class(c);
        let library = self.program.library(class.library);
        if !library.is_sdk {
            return self.marked.contains(&c);
        }
        let name = self.names.resolve(class.name);
        SDK_CLASSES
            .iter()
            .any(|(uri, classes)| *uri == library.uri && classes.contains(&name))
    }

    /// Nullability does not matter, and a type variable is its bound, through
    /// the whole chain of bounds: a parameter already passed is a circular
    /// bound, which the front end has refused already.
    fn is_immutable_type(&self, ty: TypeId) -> bool {
        let mut ty = ty;
        let mut seen = Vec::new();
        loop {
            match self.table.get(ty) {
                Type::Null => return true,
                Type::Interface { class, .. } => return self.is_marked(*class),
                Type::TypeParameter { param, .. } if !seen.contains(param) => {
                    seen.push(*param);
                    ty = self.table.param(*param).bound;
                }
                _ => return false,
            }
        }
    }

    fn element(&self, unit: UnitId, name: &[Name]) -> Option<Element> {
        let binding = match name {
            [n] => self.program.lookup_in_unit(unit, n.sym),
            [p, n] => self.program.lookup_prefixed_in_unit(unit, p.sym, n.sym),
            _ => None,
        }?;
        binding.getter
    }

    /// Is the type written at `ty` `Never` or `Never?`, through aliases and
    /// type parameters? The type table has only `Null` for `Never?`, while the
    /// front end keeps them apart and takes only `Null` as deeply immutable.
    /// `Never` is known by its name, so this is for a type that the table
    /// already gave as `Never` or `Null`.
    fn is_never(&self, unit: UnitId, ty: ast::TypeId, scope: &Scope, depth: u32) -> bool {
        let TypeKind::Named { name, args } = &self.program.unit(unit).ast.ty(ty).kind else {
            return false;
        };
        if let [n] = &name[..]
            && let Some(&never) = scope.get(&n.sym)
        {
            return never;
        }
        if name.last().map(|n| self.names.resolve(n.sym)) == Some("Never") {
            return true;
        }
        let Some((unit, target, scope)) = self.aliased(unit, name, args, scope, depth) else {
            return false;
        };
        self.is_never(unit, target, &scope, depth + 1)
    }

    /// What the alias `name` stands for, with the scope of its parameters.
    fn aliased(
        &self,
        unit: UnitId,
        name: &[Name],
        args: &[ast::TypeId],
        scope: &Scope,
        depth: u32,
    ) -> Option<(UnitId, ast::TypeId, Scope)> {
        if depth > MAX_DEPTH {
            return None;
        }
        let Some(Element::Typedef(id)) = self.element(unit, name) else {
            return None;
        };
        let alias = self.program.typedef(id);
        let ast = &self.program.unit(alias.decl.unit).ast;
        let DeclKind::Typedef(declaration) = &ast.decl(alias.decl.decl).kind else {
            return None;
        };
        let TypedefKind::Alias(target) = declaration.kind else {
            return None;
        };
        let own = self.scope_of(&alias.type_params, unit, args, scope, depth);
        Some((alias.decl.unit, target, own))
    }

    /// The scope of the parameters `params` for the written arguments `args`;
    /// without arguments each parameter is its bound.
    fn scope_of(
        &self,
        params: &[TypeParameterElement],
        unit: UnitId,
        args: &[ast::TypeId],
        scope: &Scope,
        depth: u32,
    ) -> Scope {
        if !args.is_empty() {
            return (params.iter().zip(args))
                .map(|(p, &a)| (p.name, self.is_never(unit, a, scope, depth + 1)))
                .collect();
        }
        let mut own: Scope = params.iter().map(|p| (p.name, false)).collect();
        // A bound may name a parameter that comes after it.
        for _ in params {
            for p in params {
                if let Some((unit, bound)) = p.bound
                    && self.is_never(unit, bound, &own, depth + 1)
                {
                    own.insert(p.name, true);
                }
            }
        }
        own
    }

    /// Is the type that a field `name` without a written one inherits from the
    /// superinterfaces of `class` `Never` or `Never?`? A getter decides before a
    /// setter.
    fn inherits_never(&self, class: ClassId, name: SymbolId, scope: &Scope) -> bool {
        let setter = self
            .names
            .lookup(&format!("{}_=", self.names.resolve(name)));
        [Some(name), setter]
            .into_iter()
            .flatten()
            .find_map(|accessor| self.inherited_is_never(class, accessor, scope, 0))
            .unwrap_or(false)
    }

    /// The same for one accessor, `None` when no superinterface has it.
    fn inherited_is_never(
        &self,
        class: ClassId,
        accessor: SymbolId,
        scope: &Scope,
        depth: u32,
    ) -> Option<bool> {
        if depth > MAX_DEPTH {
            return None;
        }
        let class = self.program.class(class);
        // The last mixin is the nearest one.
        (class.mixins.iter().rev())
            .chain(&class.supertype)
            .chain(&class.on)
            .chain(&class.interfaces)
            .find_map(|&(unit, ty)| {
                let (above, scope) = self.class_and_scope(unit, ty, scope)?;
                self.declared_is_never(above, accessor, &scope)
                    .or_else(|| self.inherited_is_never(above, accessor, &scope, depth + 1))
            })
    }

    /// The class written at `ty`, through aliases, with the scope of its
    /// parameters.
    fn class_and_scope(
        &self,
        unit: UnitId,
        ty: ast::TypeId,
        scope: &Scope,
    ) -> Option<(ClassId, Scope)> {
        let (mut unit, mut ty, mut scope) = (unit, ty, scope.clone());
        for depth in 0..MAX_DEPTH {
            let TypeKind::Named { name, args } = &self.program.unit(unit).ast.ty(ty).kind else {
                return None;
            };
            if let Some(Element::Class(class)) = self.element(unit, name) {
                let params = &self.program.class(class).type_params;
                return Some((class, self.scope_of(params, unit, args, &scope, depth)));
            }
            (unit, ty, scope) = self.aliased(unit, name, args, &scope, depth)?;
        }
        None
    }

    /// The same for the accessor that `class` itself declares: `None` without
    /// one, and when it has no written type and inherits its own.
    fn declared_is_never(&self, class: ClassId, accessor: SymbolId, scope: &Scope) -> Option<bool> {
        let member = *self.program.class(class).instance_members.get(&accessor)?;
        let function = self.program.function(member);
        let (unit, written) = if let Some(variable) = function.variable {
            let VariableRef::Field { unit, member, .. } =
                self.program.variables[variable.0 as usize].node
            else {
                return None;
            };
            let MemberKind::Field(list) = &self.program.unit(unit).ast.member(member).kind else {
                return None;
            };
            (unit, list.ty?)
        } else {
            let FunctionRef::Function { unit, function } = function.node else {
                return None;
            };
            let function = &self.program.unit(unit).ast.functions[function.0 as usize];
            let written = match &function.parameters {
                Some(parameters) => parameters.first()?.ty,
                None => function.return_type,
            };
            (unit, written?)
        };
        Some(self.is_never(unit, written, scope, 0))
    }

    fn class(&self, id: ClassId, found: &mut Vec<CompileError>) {
        let class = self.program.class(id);
        let Some(decl) = class.decl else { return };
        let unit = self.program.unit(decl.unit);
        let (name, final_or_sealed) = match &unit.ast.decl(decl.decl).kind {
            DeclKind::Class(c) => (c.name, c.modifiers.final_ || c.modifiers.sealed),
            DeclKind::Mixin(m) => (m.name, false),
            DeclKind::Enum(e) => (e.name, false),
            _ => return,
        };
        let mut report = |name: Name, message: &str| {
            let error = CompileError::in_source(
                &self.program.unit_path(decl.unit),
                &unit.source,
                name.span.start,
                message,
                None,
            );
            if !found.contains(&error) {
                found.push(error);
            }
        };
        let is_marked = |c: &ClassId| self.is_marked(*c);

        // The front end gives each mixin of a `with` a class of its own between
        // the superclass and the class, and `mixin M on A, B` one that
        // implements both. Those classes have no annotation. The last mixin of
        // `class C = S with M;` is applied by `C` itself.
        let mut generated = 0;
        let mut own = class.interface_classes.clone();
        let superclass = if class.kind == ClassKind::Mixin {
            if let [one] = class.on_classes[..] {
                Some(one)
            } else {
                generated = class.on_classes.len();
                if class.on_classes.iter().any(is_marked) {
                    report(name, SUBTYPE);
                }
                None
            }
        } else {
            let mut mixins = &class.mixin_classes[..];
            if class.kind == ClassKind::MixinApplication
                && let Some((last, before)) = mixins.split_last()
            {
                own.push(*last);
                mixins = before;
            }
            generated = mixins.len();
            if generated > 0
                && (mixins.iter().any(is_marked)
                    || class.supertype_class.as_ref().is_some_and(is_marked))
            {
                report(name, SUBTYPE);
            }
            class.supertype_class
        };
        let superclass = superclass.filter(|_| generated == 0);

        if !self.marked.contains(&id) {
            if superclass.iter().chain(&own).any(is_marked) {
                report(name, SUBTYPE);
            }
            return;
        }
        let object = superclass.is_none_or(|s| self.program.class(s).supertype_class.is_none());
        // The superclass of an enum is the SDK's `_Enum`.
        if generated > 0
            || class.kind == ClassKind::Enum
            || !object && !superclass.as_ref().is_some_and(is_marked)
        {
            report(name, SUPERTYPE);
        }
        if !final_or_sealed {
            report(name, FINAL_OR_SEALED);
        }
        let scope = self.scope_of(&class.type_params, decl.unit, &[], &Scope::new(), 0);
        for &field in &class.fields {
            let variable = &self.program.variables[field.0 as usize];
            let VariableRef::Field { member, index, .. } = variable.node else {
                continue;
            };
            let MemberKind::Field(list) = &unit.ast.member(member).kind else {
                continue;
            };
            // An abstract or external field is a getter and a setter.
            if list.static_ || list.abstract_ || list.external {
                continue;
            }
            let name = list.variables[index].name;
            let data = &self.outline.variables[field.0 as usize];
            let immutable = (data.inferred.or(data.declared_type))
                .is_some_and(|t| self.is_immutable_type(t))
                && !match list.ty {
                    Some(t) => self.is_never(decl.unit, t, &scope, 0),
                    None => self.inherits_never(id, variable.name, &scope),
                };
            if !immutable {
                report(name, FIELD_TYPE);
            }
            if !list.final_ || list.late {
                report(name, FIELD_MODIFIERS);
            }
        }
    }
}
