//! The annotations of JavaScript interop (`@JS`, `@staticInterop`, `@anonymous`,
//! `@JSExport`…), shared by the checks, by reachability and by the emitters.
//!
//! As in `pkg/_js_interop_checks/lib/src/js_interop.dart` of the SDK, an annotation
//! counts by its value: the class may be written in place, with a prefix or by a
//! `typedef`, and the value may be that of a constant or what an extension type is made
//! of (`@Mark(JS('name'))`). Another class of the same name is none of them.

use crate::annotations::{annotated_constant, written_element};
use crate::const_eval::evaluation::Engine;
use crate::const_eval::value::{Field, InstanceState};
use crate::{BodyTypes, CoreTypes, OutlineTypes, Type, TypeTable};
use dartforge_diagnostics::Span;
use dartforge_elements::model::{
    ClassId, ClassKind, Element, FunctionElementId, FunctionRef, LibraryId, Program, UnitId,
    VariableId, VariableRef,
};
use dartforge_frontend::ast;
use dartforge_intern::{Interner, SymbolId};
use rustc_hash::{FxHashMap, FxHashSet};

/// `@JS` of `package:js`.
pub const PACKAGE_JS: u8 = 1;
/// `@JS` of `dart:js_interop`.
pub const DART_JS: u8 = 2;
/// `@JS` of either.
pub const ANY_JS: u8 = PACKAGE_JS | DART_JS;
pub const ANONYMOUS: u8 = 4;
pub const STATIC: u8 = 8;
pub const TRUST: u8 = 16;
pub const EXPORT: u8 = 32;
/// `@Native` of the SDK's own libraries.
pub const NATIVE: u8 = 64;

/// The library `uri` declares some of the annotations.
pub fn declares_them(uri: &str) -> bool {
    matches!(
        uri,
        "package:js/js.dart" | "dart:_js_annotations" | "dart:js_interop"
    )
}

/// Whether the annotation `a`, written in `unit`, may be one of interop by where what
/// its name refers to is declared: no type is needed. For an annotation of a member, the
/// caller first asks whether a constant of its class has the name.
pub fn may_be_one(program: &Program, unit: UnitId, a: &ast::Annotation) -> bool {
    let (library, constant) = match written_element(program, unit, a) {
        Some(Element::Class(c)) => {
            let class = program.class(c);
            let other = a.arguments.is_none() || class.kind == ClassKind::ExtensionType;
            (class.library, other)
        }
        Some(Element::Variable(v)) => (program.variable(v).library, true),
        Some(Element::Function(f)) => (program.function(f).library, true),
        // A `typedef` or a static of an extension.
        _ => return true,
    };
    let library = program.library(library);
    declares_them(&library.uri) || (constant && !library.is_sdk)
}

/// The kind of the annotations whose value is of `class`, or 0.
pub fn kind(program: &Program, interner: &Interner, class: ClassId) -> u8 {
    let c = program.class(class);
    let uri = program.library(c.library).uri.as_str();
    let name = interner.resolve(c.name);
    if uri == "dart:_js_helper" && name == "Native" {
        return NATIVE;
    }
    if !declares_them(uri) {
        return 0;
    }
    match name {
        "JS" if uri == "dart:js_interop" => DART_JS,
        "JS" => PACKAGE_JS,
        "_Anonymous" => ANONYMOUS,
        "_StaticInterop" => STATIC,
        "_TrustTypes" => TRUST,
        "JSExport" => EXPORT,
        _ => 0,
    }
}

/// What the annotations of a declaration say.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Interop {
    kinds: u8,
    /// The name in `@JS('name')`, empty when none gives one.
    pub js: String,
    /// The name in `@JSExport('name')`, empty when none gives one.
    pub export: String,
}

impl Interop {
    /// Some annotation is one of `kinds`.
    pub fn has(&self, kinds: u8) -> bool {
        self.kinds & kinds != 0
    }

    /// Adds an annotation of `kind` with the text `name`. The SDK takes the text before
    /// the first comma, and the last annotation with a text wins.
    fn add(&mut self, kind: u8, name: Option<String>) {
        self.kinds |= kind;
        let Some(name) = name else {
            return;
        };
        let name = name.split(',').next().unwrap_or_default().to_string();
        match kind {
            PACKAGE_JS | DART_JS => self.js = name,
            EXPORT => self.export = name,
            _ => {}
        }
    }
}

/// The annotated declarations of a program.
#[derive(Debug, Default)]
pub struct Annotations {
    libraries: FxHashMap<LibraryId, Interop>,
    classes: FxHashMap<ClassId, Interop>,
    /// The functions that are in the source: the accessors of a variable have those of
    /// the variable.
    functions: FxHashMap<FunctionElementId, Interop>,
    variables: FxHashMap<VariableId, Interop>,
}

/// What an annotation of interop is read from, when the annotation does not show it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The expressions of the annotation itself, by its place.
    Written(UnitId, Span),
    /// The value of a constant.
    Constant(VariableId),
    /// The `const` constructors of an extension type that an annotation calls.
    Constructors(ClassId),
}

/// What [`Annotations::read`] evaluates, outside the SDK: it needs the bodies of those
/// libraries, also when they are not the ones that compile.
pub fn sources(
    program: &Program,
    interner: &Interner,
    table: &TypeTable,
    outline: &OutlineTypes,
) -> Vec<Source> {
    if !program.libraries.iter().any(|l| declares_them(&l.uri)) {
        return Vec::new();
    }
    let marks = Marks {
        program,
        interner,
        table,
        outline,
    };
    (marks.all(false).into_iter())
        .flat_map(|(_, unit, mark)| match mark {
            Mark::Known(..) => [None, None],
            Mark::Call(a) => {
                let class = marks.created(unit, a);
                let class = class.filter(|&c| marks.is_extension_type(c));
                let written = Source::Written(unit, a.span);
                [Some(written), class.map(Source::Constructors)]
            }
            Mark::Constant(v) => [Some(Source::Constant(v)), None],
        })
        .flatten()
        .collect()
}

#[derive(Clone, Copy)]
enum Place {
    Library(LibraryId),
    Class(ClassId),
    Function(FunctionElementId),
    Variable(VariableId),
}

impl Annotations {
    /// The annotations of the program, of `dart:js_interop` and, with `sdk`, of the other
    /// libraries of the SDK.
    pub fn read(
        program: &Program,
        interner: &Interner,
        table: &TypeTable,
        outline: &OutlineTypes,
        bodies: &BodyTypes,
        sdk: bool,
    ) -> Annotations {
        let mut result = Annotations::default();
        if !program.libraries.iter().any(|l| declares_them(&l.uri)) {
            return result;
        }
        let marks = Marks {
            program,
            interner,
            table,
            outline,
        };
        let found = marks.all(sdk);

        // The engine is only for what the text does not tell.
        let evaluated = (found.iter()).any(|(_, _, m)| !matches!(m, Mark::Known(..)));
        let mut own_table = evaluated.then(|| table.clone());
        let core = own_table
            .as_mut()
            .map(|table| CoreTypes::init(table, program, interner));
        let libraries = (0..program.libraries.len())
            .map(|index| LibraryId(index as u32))
            .collect();
        let mut engine = own_table.as_mut().zip(core.as_ref()).map(|(table, core)| {
            Engine::new(program, interner, table, core, outline, bodies, &libraries)
        });
        for (place, unit, mark) in found {
            let value = match mark {
                Mark::Known(kind, name) => Some((kind, name)),
                _ => (engine.as_mut()).and_then(|e| marks.value(e, unit, mark)),
            };
            let Some((kind, name)) = value else {
                continue;
            };
            let of = match place {
                Place::Library(l) => result.libraries.entry(l).or_default(),
                Place::Class(c) => result.classes.entry(c).or_default(),
                Place::Function(f) => result.functions.entry(f).or_default(),
                Place::Variable(v) => result.variables.entry(v).or_default(),
            };
            of.add(kind, name);
        }
        result
    }

    pub fn library(&self, library: LibraryId) -> Option<&Interop> {
        self.libraries.get(&library)
    }

    pub fn class(&self, class: ClassId) -> Option<&Interop> {
        self.classes.get(&class)
    }

    /// The annotations of a function, or those of the variable that it reads or writes.
    pub fn function(&self, program: &Program, function: FunctionElementId) -> Option<&Interop> {
        match program.function(function).variable {
            Some(v) => self.variables.get(&v),
            None => self.functions.get(&function),
        }
    }

    pub fn libraries(&self) -> impl Iterator<Item = (LibraryId, &Interop)> {
        self.libraries.iter().map(|(&l, i)| (l, i))
    }

    /// The annotated functions of the source, constructors included.
    pub fn functions(&self) -> impl Iterator<Item = (FunctionElementId, &Interop)> {
        self.functions.iter().map(|(&f, i)| (f, i))
    }

    pub fn variables(&self) -> impl Iterator<Item = (VariableId, &Interop)> {
        self.variables.iter().map(|(&v, i)| (v, i))
    }

    /// The name that an export gives in JavaScript to the member `id` of the class
    /// `class`, when some annotation exports it.
    pub fn export_name(
        &self,
        program: &Program,
        interner: &Interner,
        class: ClassId,
        id: FunctionElementId,
    ) -> Option<String> {
        let exported = |i: &&Interop| i.has(EXPORT);
        match self.function(program, id).filter(exported) {
            Some(own) if !own.export.is_empty() => Some(own.export.clone()),
            None if self.class(class).filter(exported).is_none() => None,
            _ => Some(interner.resolve(program.function(id).name).to_string()),
        }
    }

    /// The names of all the members that an export of some object may have, whether
    /// or not the program exports an object that has them.
    pub fn export_names(&self, program: &Program, interner: &Interner) -> FxHashSet<String> {
        let functions = (self.functions.iter())
            .filter(|(_, i)| i.has(EXPORT))
            .map(|(&f, _)| f);
        let accessors = (self.variables.iter())
            .filter(|(_, i)| i.has(EXPORT))
            .flat_map(|(&v, _)| {
                let v = program.variable(v);
                [v.getter, v.setter].into_iter().flatten()
            });
        let inherited = (self.classes.iter())
            .filter(|(_, i)| i.has(EXPORT))
            .flat_map(|(&c, _)| program.class(c).instance_members.values().copied());
        functions
            .chain(accessors)
            .chain(inherited)
            .filter(|&id| !program.function(id).static_)
            .filter_map(|id| self.export_name(program, interner, program.function(id).class?, id))
            .collect()
    }
}

/// An annotation that is, or may be, one of interop.
enum Mark<'a> {
    /// Of this kind and with this text, as the source shows.
    Known(u8, Option<String>),
    /// A call of a constructor of one of the classes, with a text to evaluate, or of an
    /// extension type, whose value is what it is made of.
    Call(&'a ast::Annotation),
    /// The value of a constant.
    Constant(VariableId),
}

struct Marks<'a> {
    program: &'a Program,
    interner: &'a Interner,
    table: &'a TypeTable,
    outline: &'a OutlineTypes,
}

impl<'a> Marks<'a> {
    /// The annotations that are, or may be, of interop, in the order of the source for
    /// each declaration: those of the program, of `dart:js_interop` and, with `sdk`, of
    /// the other libraries of the SDK.
    fn all(&self, sdk: bool) -> Vec<(Place, UnitId, Mark<'a>)> {
        let program = self.program;
        let read: Vec<bool> = (program.libraries.iter())
            .map(|l| sdk || !l.is_sdk || l.uri == "dart:js_interop")
            .collect();
        let read = |l: LibraryId| read[l.0 as usize];
        // In the order of the source, for each declaration.
        let mut found: Vec<(Place, UnitId, Mark<'a>)> = Vec::new();
        let mut add = |place: Place, unit: UnitId, owner, metadata: &'a [ast::Annotation]| {
            for a in metadata {
                found.extend(self.of(unit, owner, a).map(|m| (place, unit, m)));
            }
        };
        for (index, library) in program.libraries.iter().enumerate() {
            let id = LibraryId(index as u32);
            let Some(&unit) = library.units.first().filter(|_| read(id)) else {
                continue;
            };
            for d in &program.unit(unit).unit.directives {
                if let ast::DirectiveKind::Library { .. } = d.kind {
                    add(Place::Library(id), unit, None, &d.metadata);
                }
            }
        }
        for (index, class) in program.classes.iter().enumerate() {
            if let Some(d) = class.decl.filter(|_| read(class.library)) {
                let declaration = program.unit(d.unit).ast.decl(d.decl);
                let place = Place::Class(ClassId(index as u32));
                add(place, d.unit, None, &declaration.metadata);
            }
        }
        // The annotated functions, by node: their elements have no link to the metadata.
        let mut functions = FxHashMap::default();
        for (index, unit) in program.units.iter().enumerate() {
            if !read(unit.library) {
                continue;
            }
            let id = UnitId(index as u32);
            for d in unit.ast.decls.iter().filter(|d| !d.metadata.is_empty()) {
                if let ast::DeclKind::Function(f) = d.kind {
                    functions.insert((id, f), &*d.metadata);
                }
            }
            for m in unit.ast.members.iter().filter(|m| !m.metadata.is_empty()) {
                if let ast::MemberKind::Method(f) = m.kind {
                    functions.insert((id, f), &*m.metadata);
                }
            }
        }
        for (index, f) in program.functions.iter().enumerate() {
            if f.variable.is_some() || !read(f.library) {
                continue;
            }
            let (unit, metadata) = match f.node {
                FunctionRef::Function { unit, function } => {
                    match functions.get(&(unit, function)) {
                        Some(&metadata) => (unit, metadata),
                        None => continue,
                    }
                }
                FunctionRef::Constructor { unit, member } => {
                    (unit, &*program.unit(unit).ast.member(member).metadata)
                }
                FunctionRef::None => continue,
            };
            let class = f.class.map(Element::Class);
            let owner = class.or(f.extension.map(Element::Extension));
            let place = Place::Function(FunctionElementId(index as u32));
            add(place, unit, owner, metadata);
        }
        for (index, v) in program.variables.iter().enumerate() {
            if !read(v.library) {
                continue;
            }
            let (unit, metadata) = match v.node {
                VariableRef::TopLevel { unit, decl, .. } => {
                    (unit, &*program.unit(unit).ast.decl(decl).metadata)
                }
                VariableRef::Field { unit, member, .. } => {
                    (unit, &*program.unit(unit).ast.member(member).metadata)
                }
                _ => continue,
            };
            let class = v.class.map(Element::Class);
            let owner = class.or(v.extension.map(Element::Extension));
            add(
                Place::Variable(VariableId(index as u32)),
                unit,
                owner,
                metadata,
            );
        }
        found
    }

    fn kind(&self, class: ClassId) -> u8 {
        kind(self.program, self.interner, class)
    }

    fn is_object(&self, class: ClassId) -> bool {
        let c = self.program.class(class);
        Some(c.library) == self.program.core && self.interner.resolve(c.name) == "Object"
    }

    fn is_extension_type(&self, class: ClassId) -> bool {
        self.program.class(class).kind == ClassKind::ExtensionType
    }

    /// The class or the extension type whose constructor the annotation `a` calls.
    fn created(&self, unit: UnitId, a: &ast::Annotation) -> Option<ClassId> {
        match written_element(self.program, unit, a)? {
            Element::Class(c) => Some(c),
            Element::Typedef(t) => {
                let target = self.outline.typedefs[t.0 as usize].target_type;
                match self.table.get(target) {
                    Type::Interface { class, .. } | Type::ExtensionType { decl: class, .. } => {
                        Some(*class)
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The annotation `a`, written in `unit`, if by what its name refers to it may be
    /// one of interop. `owner` is the class or the extension of an annotated member.
    fn of(&self, unit: UnitId, owner: Option<Element>, a: &'a ast::Annotation) -> Option<Mark<'a>> {
        let (program, outline, table) = (self.program, self.outline, self.table);
        if let Some(v) = annotated_constant(program, outline, table, unit, owner, a) {
            return self.constant(v);
        }
        let arguments = a.arguments.as_ref()?;
        if owner.is_some_and(|o| has_member(program, o, a.name.first().map(|n| n.sym))) {
            return None;
        }
        let class = self.created(unit, a)?;
        if self.is_extension_type(class) {
            return Some(Mark::Call(a));
        }
        let kind = self.kind(class);
        if kind == 0 {
            return None;
        }
        let Some(text) = arguments.args.first() else {
            // `JSExport` has an empty name by default, and the others none.
            return Some(Mark::Known(kind, (kind == EXPORT).then(String::new)));
        };
        match &program.unit(unit).ast.expr(text.value).kind {
            ast::ExprKind::String(s) => match s.constant_value() {
                Some(value) => Some(Mark::Known(kind, Some(value.to_string_lossy()))),
                None => Some(Mark::Call(a)),
            },
            _ => Some(Mark::Call(a)),
        }
    }

    /// The constant `v`, if it may be an annotation of interop by its type: only such a
    /// constant is evaluated.
    fn constant(&self, v: VariableId) -> Option<Mark<'a>> {
        let variable = self.program.variable(v);
        if !variable.const_ {
            return None;
        }
        let types = &self.outline.variables[v.0 as usize];
        let class = match types
            .inferred
            .or(types.declared_type)
            .map(|t| self.table.get(t))
        {
            Some(Type::Interface { class, .. }) => Some(*class),
            _ => None,
        };
        // Those of the SDK (`anonymous`, `staticInterop`) are of a class without a text.
        if self.program.library(variable.library).is_sdk {
            let kind = class.map_or(0, |c| self.kind(c));
            return (kind != 0).then_some(Mark::Known(kind, None));
        }
        // A wider type may hide the class of the value.
        let other = class.is_some_and(|c| self.kind(c) == 0 && !self.is_object(c));
        (!other).then_some(Mark::Constant(v))
    }

    /// The kind and the text of `mark` by its value, when it is an annotation of interop.
    fn value(
        &self,
        engine: &mut Engine<'_>,
        unit: UnitId,
        mark: Mark<'_>,
    ) -> Option<(u8, Option<String>)> {
        let value = match mark {
            Mark::Known(kind, name) => return Some((kind, name)),
            Mark::Call(a) => engine.evaluate_annotation(unit, a),
            Mark::Constant(v) => engine.variable_value(v)?.value().cloned(),
        }?;
        let Type::Interface { class, .. } = engine.table.get(value.ty) else {
            return None;
        };
        let kind = self.kind(*class);
        if kind == 0 {
            return None;
        }
        let InstanceState::Generic { fields, .. } = &value.state else {
            return Some((kind, None));
        };
        let name = fields.iter().find_map(|(field, value)| {
            matches!(field, Field::MemberName(n) if self.interner.resolve(*n) == "name")
                .then(|| value.as_text())?
        });
        Some((kind, name.map(|text| String::from_utf16_lossy(text))))
    }
}

/// The class or extension `owner` declares `name`, which hides the one of the library.
pub(crate) fn has_member(program: &Program, owner: Element, name: Option<SymbolId>) -> bool {
    let Some(name) = name else {
        return false;
    };
    let (statics, members) = match owner {
        Element::Class(c) => {
            let c = program.class(c);
            (&c.static_members, &c.instance_members)
        }
        Element::Extension(e) => {
            let e = &program.extensions[e.0 as usize];
            (&e.static_members, &e.instance_members)
        }
        _ => return false,
    };
    statics.contains_key(&name) || members.contains_key(&name)
}
