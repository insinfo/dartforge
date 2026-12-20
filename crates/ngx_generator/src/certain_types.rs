//! What the declarations tell for certain about the types a template reads, for
//! the diagnostic of the members that do not exist (NGX2339). Dart, which infers
//! the types of the generated code, has the last word: what is not certain here
//! is unknown, and is not reported.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use rustc_hash::{FxHashMap, FxHashSet};

use crate::member_types::{SourceType, function_return_type, initializer_callee_of};
use crate::metadata::is_framework_library;
use crate::names::{mentions, parse_type_parameters, trim};
use crate::program::{
    ClassRef, Declaration, DeclarationKind, Library, Program, RUNTIME, resolve_reference,
};
use crate::scanner::{ClassInfo, ClassKind, ConstExpr, DirectiveKind, ExprKind, MethodKind};

/// The type of an expression.
#[derive(Clone)]
pub(crate) struct CertainType {
    /// The type. `None` when only `call_result` is known.
    pub ty: Option<SourceType>,
    /// What calling the value gives: the value of a signal.
    pub call_result: Option<SourceType>,
}

/// A member of a class.
#[derive(Clone)]
pub(crate) struct CertainMember {
    pub ty: Option<CertainType>,
    pub is_method: bool,
}

/// The instance members of a class, inherited ones included.
struct MemberSet {
    names: FxHashSet<String>,
    /// Whether the class has no other member.
    is_complete: bool,
    /// The URIs of the libraries that declare the class and its supertypes.
    libraries: FxHashSet<String>,
}

/// The extensions a library may see, and the libraries that depend on the
/// platform it is compiled for.
struct Surroundings {
    extension_members: FxHashSet<String>,
    is_complete: bool,
    /// The URIs of the libraries that a conditional import or export replaces.
    conditional: FxHashSet<String>,
}

/// Answers for one compilation: it remembers the declarations it has read.
pub(crate) struct CertainTypes<'p> {
    program: &'p Program,
    member_sets: RefCell<FxHashMap<(*const Library, usize), Rc<MemberSet>>>,
    surroundings: RefCell<Option<Rc<Surroundings>>>,
}

/// The members of every object.
const OBJECT_MEMBERS: [&str; 4] = ["hashCode", "runtimeType", "toString", "noSuchMethod"];

/// Whether `c` has the members that its declaration and supertypes list. Enums,
/// extensions and extension types have others.
fn is_class(c: &ClassInfo) -> bool {
    !c.is_augment()
        && matches!(
            c.kind,
            ClassKind::Class | ClassKind::Mixin | ClassKind::MixinApplication
        )
}

fn supertypes(c: &ClassInfo) -> impl Iterator<Item = &String> {
    c.mixins
        .iter()
        .chain(&c.superclass)
        .chain(&c.interfaces)
        .chain(&c.on_types)
}

impl<'p> CertainTypes<'p> {
    pub fn new(program: &'p Program) -> Self {
        CertainTypes {
            program,
            member_sets: RefCell::default(),
            surroundings: RefCell::default(),
        }
    }

    /// The declared type `ty`.
    pub fn of(&self, ty: SourceType) -> CertainType {
        let is_signal = matches!(
            ty.name(),
            "Signal"
                | "WritableSignal"
                | "InputSignal"
                | "InputSignalWithTransform"
                | "ModelSignal"
        ) && self
            .resolve(&ty)
            .is_some_and(|d| is_framework_library(&d.library.uri));
        CertainType {
            call_result: if is_signal { ty.argument(0) } else { None },
            ty: Some(ty),
        }
    }

    /// The elements of `ty`, an iterable of dart:core.
    pub fn element_of(&self, ty: &SourceType) -> Option<SourceType> {
        self.is_core(ty).then(|| ty.element()).flatten()
    }

    /// What `[key]` gives for `ty`, a list or a map of dart:core.
    pub fn entry_of(&self, ty: &SourceType) -> Option<SourceType> {
        if !self.is_core(ty) {
            return None;
        }
        match ty.name() {
            "Map" => ty.argument(1),
            "List" => ty.argument(0),
            _ => None,
        }
    }

    /// Whether no library that can be read declares `ty`.
    fn is_core(&self, ty: &SourceType) -> bool {
        matches!(self.lookup(ty), Ok(None))
    }

    /// The declaration of `ty`. Fails when the name is ambiguous.
    fn lookup(&self, ty: &SourceType) -> Result<Option<Declaration>, ()> {
        let name = ty.text.split('<').next().unwrap_or("").replace('?', "");
        let name = trim(&name);
        let (prefix, name) = match name.split_once('.') {
            Some((p, n)) => (Some(p), n),
            None => (None, name),
        };
        self.program.resolve(&ty.unit, name, prefix).map_err(|_| ())
    }

    fn resolve(&self, ty: &SourceType) -> Option<Declaration> {
        self.lookup(ty).ok().flatten()
    }

    fn has_errors(&self, library: &Arc<Library>) -> bool {
        let parts = || self.program.parts_of(library);
        !library.info.errors.is_empty() || parts().iter().any(|p| !p.info.errors.is_empty())
    }

    fn members_of(&self, unit: &Arc<Library>, class: &ClassRef) -> Rc<MemberSet> {
        let key = (Arc::as_ptr(&class.unit), class.index);
        if let Some(set) = self.member_sets.borrow().get(&key) {
            return Rc::clone(set);
        }
        let mut set = MemberSet {
            names: OBJECT_MEMBERS.map(str::to_string).into_iter().collect(),
            is_complete: true,
            libraries: FxHashSet::default(),
        };
        self.visit_members(unit, class, &mut set, &mut FxHashSet::default());
        let set = Rc::new(set);
        self.member_sets.borrow_mut().insert(key, Rc::clone(&set));
        set
    }

    fn visit_members(
        &self,
        unit: &Arc<Library>,
        class: &ClassRef,
        set: &mut MemberSet,
        seen: &mut FxHashSet<(*const Library, usize)>,
    ) {
        if !seen.insert((Arc::as_ptr(&class.unit), class.index)) {
            return;
        }
        let library = unit.owner();
        let c = class.info();
        if !is_class(c) || self.has_errors(&library) {
            set.is_complete = false;
        }
        set.libraries.insert(library.uri.clone());
        for f in c.fields.iter().filter(|f| !f.is_static) {
            set.names.insert(f.name.clone());
        }
        for m in c.methods.iter().filter(|m| !m.is_static) {
            set.names.insert(m.name.clone());
            if m.name == "noSuchMethod" {
                set.is_complete = false;
            }
        }
        for t in supertypes(c) {
            match self.lookup(&SourceType::new(t, unit)) {
                Ok(Some(Declaration {
                    library,
                    class: Some(class),
                    ..
                })) => self.visit_members(&library, &class, set, seen),
                Ok(None) if trim(t) == "Object" => {}
                _ => set.is_complete = false,
            }
        }
    }

    /// The instance member `name` of `class`, whose types are written in `unit`.
    /// `None` when it is not known.
    pub fn member(
        &self,
        unit: &Arc<Library>,
        class: &ClassRef,
        name: &str,
    ) -> Option<CertainMember> {
        if !self.members_of(unit, class).names.contains(name) {
            return None;
        }
        let mut passed: Vec<(Arc<Library>, ClassRef)> = Vec::new();
        let (mut unit, mut class) = (Arc::clone(unit), class.clone());
        loop {
            if !is_class(class.info()) || passed.iter().any(|(_, c)| c.same(&class)) {
                return None;
            }
            if let Some(own) = self.declared(&unit, class.info(), name) {
                // A mixin or an interface of a subclass may refine the type.
                let refined = passed.iter().any(|(unit, c)| {
                    let c = c.info();
                    let types = c.mixins.iter().chain(&c.interfaces).chain(&c.on_types);
                    self.may_declare(unit, types, name)
                });
                return (!refined).then_some(own);
            }
            let superclass = class.info().superclass.as_ref()?;
            let declaration = self.resolve(&SourceType::new(superclass, &unit))?;
            passed.push((unit, class));
            (unit, class) = (declaration.library, declaration.class?);
        }
    }

    fn may_declare<'t>(
        &self,
        unit: &Arc<Library>,
        types: impl Iterator<Item = &'t String>,
        name: &str,
    ) -> bool {
        for t in types {
            let Some(Declaration {
                library,
                class: Some(class),
                ..
            }) = self.resolve(&SourceType::new(t, unit))
            else {
                if trim(t) == "Object" {
                    continue;
                }
                return true;
            };
            let set = self.members_of(&library, &class);
            if !set.is_complete || set.names.contains(name) {
                return true;
            }
        }
        false
    }

    /// The member `name` that `c` itself declares.
    fn declared(&self, unit: &Arc<Library>, c: &ClassInfo, name: &str) -> Option<CertainMember> {
        let declared_type = |ty: &String, type_parameters: Option<&str>| {
            let names: Vec<String> = [c.type_parameters.as_deref(), type_parameters]
                .into_iter()
                .filter_map(parse_type_parameters)
                .flatten()
                .map(|p| p.name)
                .collect();
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            (!mentions(ty, &names)).then(|| self.of(SourceType::new(ty, unit)))
        };
        if let Some(f) = c.fields.iter().find(|f| f.name == name && !f.is_static) {
            let ty = match &f.ty {
                Some(ty) => declared_type(ty, None),
                // Its type may be the one of the member it overrides.
                None if self.may_declare(unit, supertypes(c), name) => None,
                None => self.inferred(unit, f.initializer.as_ref()),
            };
            return Some(CertainMember {
                ty,
                is_method: false,
            });
        }
        let mut setter = None;
        for m in c.methods.iter().filter(|m| m.name == name && !m.is_static) {
            if m.kind == MethodKind::Setter {
                setter = Some(CertainMember {
                    ty: None,
                    is_method: false,
                });
                continue;
            }
            let ty = m.return_type.as_ref();
            return Some(CertainMember {
                ty: ty.and_then(|t| declared_type(t, m.type_parameters.as_deref())),
                is_method: m.kind == MethodKind::Method,
            });
        }
        setter
    }

    /// The type that Dart infers for a member initialized with `e`.
    fn inferred(&self, unit: &Arc<Library>, e: Option<&ConstExpr>) -> Option<CertainType> {
        let ExprKind::Instantiation(e) = &e?.kind else {
            return None;
        };
        let arguments = e.type_arguments.as_deref().unwrap_or("");
        let qualified = |name: String| match &e.prefix {
            Some(p) => format!("{p}.{name}"),
            None => name,
        };
        let declaration = self.resolve(&SourceType::new(qualified(e.type_name.clone()), unit))?;
        if let Some(class) = &declaration.class {
            let info = class.info();
            // `Foo.create()` may be a static method, of any type.
            let is_constructor = e
                .constructor_name
                .as_ref()
                .is_none_or(|n| info.constructors.iter().any(|k| k.name.as_ref() == Some(n)));
            let name = qualified(format!("{}{arguments}", e.type_name));
            return (is_class(info) && is_constructor).then(|| CertainType {
                ty: Some(SourceType::new(name, unit)),
                call_result: None,
            });
        }
        let value = |result: Option<SourceType>| {
            Some(CertainType {
                ty: None,
                call_result: Some(result?),
            })
        };
        if is_framework_library(&declaration.library.uri) {
            let list = SourceType::new(format!("_{arguments}"), unit);
            let argument = (list.argument_count() == 1).then(|| list.argument(0));
            let argument = argument.flatten();
            match initializer_callee_of(self.program, unit, e.callee()).as_str() {
                "signal" | "model" | "input" => {
                    return value(match argument {
                        None if arguments.is_empty() => {
                            self.inferred(unit, e.arguments.positional.first())?.ty
                        }
                        argument => argument,
                    });
                }
                "computed" | "model.required" | "input.required" => return value(argument),
                // Without a type argument, `inject` gives `dynamic`.
                "inject" => return argument.map(|a| self.of(a)),
                _ => {}
            }
        }
        if declaration.kind != DeclarationKind::Function || e.constructor_name.is_some() {
            return None;
        }
        let library = &declaration.library;
        let (ty, _) = function_return_type(self.program, library, &e.type_name)?;
        Some(self.of(SourceType::new(ty, library)))
    }

    /// The class that `ty` names.
    pub fn class_of(&self, ty: &SourceType) -> Option<(Arc<Library>, ClassRef)> {
        let d = self.resolve(ty)?;
        let class = d.class.filter(|c| is_class(c.info()))?;
        Some((d.library, class))
    }

    /// Whether the code generated for `library` cannot read the member `name` of
    /// an instance of `class`, whose types are written in `unit`.
    pub fn is_missing(
        &self,
        library: &Arc<Library>,
        unit: &Arc<Library>,
        class: &ClassRef,
        name: &str,
    ) -> bool {
        let members = self.members_of(unit, class);
        if members.names.contains(name) || !members.is_complete {
            return false;
        }
        let around = Rc::clone(
            self.surroundings
                .borrow_mut()
                .get_or_insert_with(|| Rc::new(self.surroundings_of(&library.owner()))),
        );
        around.is_complete
            && !around.extension_members.contains(name)
            && members.libraries.is_disjoint(&around.conditional)
    }

    /// Reads the libraries that `library` reaches. The generated library imports
    /// more than its source does, so every extension that they declare counts.
    fn surroundings_of(&self, library: &Arc<Library>) -> Surroundings {
        let program = self.program;
        let mut out = Surroundings {
            // dart:js_interop has extensions on every type.
            extension_members: ["jsify", "toJSBox", "toExternalReference"]
                .map(str::to_string)
                .into_iter()
                .collect(),
            is_complete: true,
            conditional: FxHashSet::default(),
        };
        // What the library sees: its imports, with what they export. A library
        // that is missing hides the names it gives to the code that sees it.
        let load = |from: &Library, uri: &str| -> Result<Option<Arc<Library>>, ()> {
            let target = resolve_reference(&from.uri, uri).ok_or(())?;
            if target.starts_with("dart:") {
                return Ok(None);
            }
            program.load(&target).map(Some).ok_or(())
        };
        let mut visible: FxHashSet<String> = FxHashSet::default();
        let mut stack = vec![Arc::clone(library)];
        for d in &library.info.directives {
            if d.kind == DirectiveKind::Import {
                match load(library, &d.uri) {
                    Ok(target) => stack.extend(target),
                    Err(()) => out.is_complete = false,
                }
            }
        }
        while let Some(node) = stack.pop() {
            if !visible.insert(node.uri.clone()) {
                continue;
            }
            if self.has_errors(&node) {
                out.is_complete = false;
            }
            for d in &node.info.directives {
                if !matches!(d.kind, DirectiveKind::Export | DirectiveKind::Part) {
                    continue;
                }
                match load(&node, &d.uri) {
                    Ok(target) if d.kind == DirectiveKind::Export => stack.extend(target),
                    Ok(_) => {}
                    Err(()) => out.is_complete = false,
                }
            }
        }

        let mut queue = vec![Arc::clone(library)];
        queue.extend(program.load(RUNTIME));
        let mut seen: FxHashSet<String> = FxHashSet::default();
        while let Some(node) = queue.pop() {
            if !seen.insert(node.uri.clone()) {
                continue;
            }
            for c in &node.info.classes {
                if c.kind == ClassKind::Extension {
                    let methods = c.methods.iter().filter(|m| !m.is_static);
                    let fields = c.fields.iter().filter(|f| !f.is_static);
                    out.extension_members
                        .extend(methods.map(|m| m.name.clone()));
                    out.extension_members.extend(fields.map(|f| f.name.clone()));
                }
            }
            for d in &node.info.directives {
                if matches!(d.kind, DirectiveKind::Library | DirectiveKind::PartOf) {
                    continue;
                }
                let target = load(&node, &d.uri).ok().flatten();
                queue.extend(target.clone());
                if d.configurations.is_empty() {
                    continue;
                }
                replaced(program, target, &mut out.conditional);
                for uri in &d.configurations {
                    queue.extend(load(&node, uri).ok().flatten());
                }
            }
        }
        out
    }
}

/// Adds the library `node`, which another platform replaces, and what it
/// exports.
fn replaced(program: &Program, node: Option<Arc<Library>>, out: &mut FxHashSet<String>) {
    let Some(node) = node else { return };
    if !out.insert(node.uri.clone()) {
        return;
    }
    let exports = node.info.directives.iter();
    for d in exports.filter(|d| d.kind == DirectiveKind::Export) {
        replaced(program, program.load_directive(&node, d), out);
    }
}

/// A type without the final `?`, as messages name it.
pub(crate) fn displayed_type(ty: &SourceType) -> &str {
    let t = trim(&ty.text);
    t.strip_suffix('?')
        .map_or(t, |t| t.trim_end_matches(crate::names::is_trimmed))
}
