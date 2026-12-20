//! Rules of the AngularDart dialect about types and providers.
//!
//! The annotations of `package:ngx_next/compat/ngdart/angular.dart` select the
//! dialect of a class. Classes of both dialects can use each other.

use std::sync::Arc;

use crate::metadata::is_compat_library;
use crate::names::{split_type_name, trim};
use crate::program::{ClassRef, Declaration, DeclarationKind, Library, Program};
use crate::scanner::{
    ClassKind, ConstExpr, DirectiveKind, ExprKind, Instantiation, MethodKind, Parameter,
};

/// Whether `lib` imports the Dart library `uri` with `prefix` and sees `name` in it.
fn imports_dart(lib: &Arc<Library>, uri: &str, prefix: Option<&str>, name: &str) -> bool {
    lib.owner().info.directives.iter().any(|d| {
        d.kind == DirectiveKind::Import
            && d.uri == uri
            && d.prefix.as_deref() == prefix
            && d.allows(name)
    })
}

/// Whether a type is a DOM element class of `package:web`, `dart:html` or `dart:svg`.
pub fn is_dom_element_type(program: &Program, lib: &Arc<Library>, ty: &str) -> bool {
    let (prefix, name) = split_type_name(ty);
    if !name.ends_with("Element") {
        return false;
    }
    match program.resolve(lib, name, prefix) {
        Err(_) => false,
        Ok(Some(d)) => d.library.uri.starts_with("package:web/"),
        Ok(None) => {
            imports_dart(lib, "dart:html", prefix, name)
                || imports_dart(lib, "dart:svg", prefix, name)
        }
    }
}

/// Whether a constructor parameter of this type gets the host element.
pub fn is_host_element_type(program: &Program, lib: &Arc<Library>, ty: &str) -> bool {
    matches!(
        split_type_name(ty).1,
        "Element" | "HtmlElement" | "HTMLElement"
    ) && is_dom_element_type(program, lib, ty)
}

/// The type argument of a `List` or an `Iterable`.
pub fn iterable_element_type(ty: &str) -> Option<String> {
    let t = trim(ty);
    let t = trim(t.strip_suffix('?').unwrap_or(t));
    let rest = t
        .strip_prefix("List")
        .or_else(|| t.strip_prefix("Iterable"))?;
    let inner = rest.trim_start().strip_prefix('<')?.strip_suffix('>')?;
    (!inner.contains(['\n', '\r'])).then(|| trim(inner).to_string())
}

/// A function that a provider calls.
pub struct FunctionTarget {
    /// The file that declares it.
    pub unit: Arc<Library>,
    /// `name` or `Class.name`.
    pub name: String,
    pub parameters: Vec<Parameter>,
}

/// Finds what providers construct: the classes whose constructors and the
/// functions whose parameters need dependencies.
pub struct ProviderScanner<'a> {
    program: &'a Program,
    /// The classes, under the URI of their library and their name.
    pub classes: Vec<(String, ClassRef)>,
    pub functions: Vec<(String, FunctionTarget)>,
    visited: Vec<String>,
}

fn has_prefix(lib: &Arc<Library>, name: &str) -> bool {
    [lib, &lib.owner()].iter().any(|l| {
        l.info
            .directives
            .iter()
            .any(|d| d.kind == DirectiveKind::Import && d.prefix.as_deref() == Some(name))
    })
}

impl<'a> ProviderScanner<'a> {
    /// Creates a scanner that has found nothing.
    pub fn new(program: &'a Program) -> Self {
        ProviderScanner {
            program,
            classes: Vec::new(),
            functions: Vec::new(),
            visited: Vec::new(),
        }
    }

    fn resolve(&self, lib: &Arc<Library>, name: &str, prefix: Option<&str>) -> Option<Declaration> {
        self.program.resolve(lib, name, prefix).ok().flatten()
    }

    /// Scans a providers expression of `lib`.
    pub fn scan(&mut self, lib: &Arc<Library>, e: &ConstExpr) {
        match &e.kind {
            ExprKind::List(l, _) => l.iter().for_each(|x| self.scan(lib, x)),
            ExprKind::Spread(x) => self.scan(lib, x),
            ExprKind::Identifier { prefix, name } => self.reference(lib, name, prefix.as_deref()),
            ExprKind::PropertyAccess { target, name } => {
                if let ExprKind::Identifier {
                    prefix: None,
                    name: p,
                } = &target.kind
                    && has_prefix(lib, p)
                {
                    self.reference(lib, name, Some(p));
                }
            }
            ExprKind::Instantiation(i) => self.instantiation(lib, i),
            _ => {}
        }
    }

    fn reference(&mut self, lib: &Arc<Library>, name: &str, prefix: Option<&str>) {
        let Some(decl) = self.resolve(lib, name, prefix) else {
            return;
        };
        match decl.kind {
            DeclarationKind::Class => self.add_class(&decl),
            DeclarationKind::Variable => {
                let key = format!("{}#{}", decl.library.uri, decl.name);
                if self.visited.contains(&key) {
                    return;
                }
                self.visited.push(key);
                let mut units = vec![Arc::clone(&decl.library)];
                units.extend(self.program.parts_of(&decl.library));
                for unit in units {
                    for v in unit.info.variables.iter().filter(|v| v.name == decl.name) {
                        if let Some(e) = &v.initializer {
                            self.scan(&unit, e);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn add_class(&mut self, decl: &Declaration) {
        let Some(class) = decl
            .class
            .as_ref()
            .filter(|c| c.info().kind == ClassKind::Class)
        else {
            return;
        };
        let key = format!("{}#{}", decl.library.uri, decl.name);
        if !self.classes.iter().any(|(k, _)| *k == key) {
            self.classes.push((key, class.clone()));
        }
    }

    fn instantiation(&mut self, lib: &Arc<Library>, e: &Instantiation) {
        let (prefix, name) = match (&e.prefix, e.type_name.split_once('.')) {
            (None, Some((p, n))) => (Some(p), n),
            (p, _) => (p.as_deref(), e.type_name.as_str()),
        };
        if !self
            .resolve(lib, name, prefix)
            .is_some_and(|d| is_compat_library(&d.library.uri))
        {
            return;
        }
        let args = &e.arguments;
        let first = args.positional.first();
        match name {
            "Module" => {
                for k in ["include", "provide"] {
                    if let Some(v) = args.get(k) {
                        self.scan(lib, v);
                    }
                }
            }
            "ClassProvider" => {
                let own = first.filter(|_| e.constructor_name.is_none());
                if let Some(t) = args.get("useClass").or(own) {
                    self.class_target(lib, t);
                }
            }
            "FactoryProvider" => {
                if let Some(f) = args
                    .positional
                    .get(1)
                    .filter(|_| args.get("deps").is_none())
                {
                    self.function_target(lib, f);
                }
            }
            "Provider" | "provide" => {
                if let Some(c) = args.get("useClass") {
                    self.class_target(lib, c);
                } else if let Some(f) = args.get("useFactory") {
                    if args.get("deps").is_none() {
                        self.function_target(lib, f);
                    }
                } else if args.get("useValue").is_none()
                    && args.get("useExisting").is_none()
                    && let Some(t) = first
                {
                    self.class_target(lib, t);
                }
            }
            _ => {}
        }
    }

    fn class_target(&mut self, lib: &Arc<Library>, e: &ConstExpr) {
        let (name, prefix) = match &e.kind {
            ExprKind::Identifier { prefix, name } => (name, prefix.as_deref()),
            ExprKind::PropertyAccess { target, name } => match &target.kind {
                ExprKind::Identifier {
                    prefix: None,
                    name: p,
                } => (name, Some(p.as_str())),
                _ => return,
            },
            _ => return,
        };
        if let Some(decl) = self.resolve(lib, name, prefix) {
            self.add_class(&decl);
        }
    }

    fn add_function(
        &mut self,
        library: &Library,
        unit: &Arc<Library>,
        name: String,
        parameters: &[Parameter],
    ) {
        let key = format!("{}#{name}", library.uri);
        if !self.functions.iter().any(|(k, _)| *k == key) {
            self.functions.push((
                key,
                FunctionTarget {
                    unit: Arc::clone(unit),
                    name,
                    parameters: parameters.to_vec(),
                },
            ));
        }
    }

    fn top_level_target(&mut self, lib: &Arc<Library>, name: &str, prefix: Option<&str>) {
        let Some(decl) = self
            .resolve(lib, name, prefix)
            .filter(|d| d.kind == DeclarationKind::Function)
        else {
            return;
        };
        let mut units = vec![Arc::clone(&decl.library)];
        units.extend(self.program.parts_of(&decl.library));
        for unit in &units {
            for f in &unit.info.functions {
                if f.name == name && f.kind == MethodKind::Method {
                    self.add_function(&decl.library, unit, name.to_string(), &f.parameters);
                }
            }
        }
    }

    fn function_target(&mut self, lib: &Arc<Library>, e: &ConstExpr) {
        match &e.kind {
            ExprKind::Identifier { prefix, name } => {
                self.top_level_target(lib, name, prefix.as_deref());
            }
            ExprKind::PropertyAccess { target, name } => {
                let ExprKind::Identifier {
                    prefix,
                    name: class,
                } = &target.kind
                else {
                    return;
                };
                if prefix.is_none() && has_prefix(lib, class) {
                    return self.top_level_target(lib, name, Some(class));
                }
                let Some(decl) = self.resolve(lib, class, prefix.as_deref()) else {
                    return;
                };
                let Some(c) = &decl.class else { return };
                for m in &c.info().methods {
                    if m.name == *name && m.is_static && m.kind == MethodKind::Method {
                        self.add_function(
                            &decl.library,
                            &c.unit,
                            format!("{class}.{name}"),
                            &m.parameters,
                        );
                    }
                }
            }
            _ => {}
        }
    }
}
