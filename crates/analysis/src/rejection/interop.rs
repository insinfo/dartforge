//! The checks of JavaScript interop of the official web compilers: what an
//! `external` member may be, the classes and extension types that a JavaScript
//! object may have, the types that cross to JavaScript, and the calls of
//! `toJS`, `isA`, `createJSInteropWrapper` and `createStaticInteropMock`.
//!
//! They are of `pkg/_js_interop_checks` in the SDK (`js_interop_checks.dart`,
//! `export_checker.dart`, `static_interop_mock_validator.dart` and
//! `shared_interop_transformer.dart`), with its rules and its texts, and run
//! only for the web: the VM and the analyzer accept these programs. The few
//! rules that differ between SDK 3.6.2 and SDK 3.14.5 follow the SDK in use
//! ([`Checks::newer`]).

use super::Analyzed;
use dartforge_diagnostics::{Diagnostic, Severity, Span};
use dartforge_elements::model::{
    ClassId, ClassKind, DeclRef, Element, ExtensionId, FunctionElementId, FunctionKind,
    FunctionRef, LibraryId, Program, UnitId, UnitRole, VariableId, VariableRef,
};
use dartforge_frontend::ast::{self, DeclKind, ExprId, ExprKind, MemberKind, ParameterKind};
use dartforge_types::annotations::annotated_constant;
use dartforge_types::const_eval::evaluation::Engine;
use dartforge_types::const_eval::value::{Field, InstanceState};
use dartforge_types::resolved::{MemberRef, Resolved};
use dartforge_types::{SubtypeEnv, Type, TypeId, TypeParamId, TypeTable, is_subtype};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex, PoisonError};

mod exports;

/// `@JS` of `package:js`.
const PACKAGE_JS: u8 = 1;
/// `@JS` of `dart:js_interop`.
const DART_JS: u8 = 2;
/// `@JS` of either.
const ANY_JS: u8 = PACKAGE_JS | DART_JS;
const ANONYMOUS: u8 = 4;
const STATIC: u8 = 8;
const TRUST: u8 = 16;
const EXPORT: u8 = 32;
/// `@Native` of the SDK's own libraries.
const NATIVE: u8 = 64;

/// The annotations of a declaration that the checks read.
#[derive(Clone, Default)]
struct Marks {
    kinds: u8,
    /// The name in `@JS('name')`.
    js: String,
    /// The name in `@JSExport('name')`.
    export: String,
}

impl Marks {
    fn has(&self, kinds: u8) -> bool {
        self.kinds & kinds != 0
    }
}

/// The type of JavaScript under an interop type (`getCoreInteropType`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Core {
    /// An extension type of `dart:js_interop` (`JSObject`).
    Js(ClassId),
    /// A `@staticInterop` class, or a class of `dart:html` and the like.
    Class,
}

/// What an `external` member of an extension belongs to.
#[derive(Clone, Copy)]
struct Annotatable {
    /// Its types follow `dart:js_interop`.
    typed: bool,
}

struct Checks<'a> {
    program: &'a Program,
    outline: &'a dartforge_types::OutlineTypes,
    /// Evaluates the annotations; holds the types and the names.
    engine: Engine<'a>,
    /// The SDK has the rules of 3.14.
    newer: bool,
    /// The annotations of the judged declarations, by node.
    functions: HashMap<(UnitId, ast::FunctionId), Marks>,
    constructors: HashMap<(UnitId, ast::MemberId), Marks>,
    fields: HashMap<(UnitId, ast::MemberId), Marks>,
    variables: HashMap<(UnitId, ast::DeclId), Marks>,
    classes: HashMap<ClassId, Rc<Marks>>,
    cores: HashMap<ClassId, Option<Core>>,
    exports: exports::Exports,
    found: Vec<(UnitId, Diagnostic)>,
}

/// The interop errors of `libraries`, which are of the user.
pub(super) fn errors(
    a: &mut Analyzed<'_>,
    libraries: &[LibraryId],
    found: &mut Vec<(UnitId, Diagnostic)>,
) {
    let program = a.program;
    let interop = program.libraries.iter().any(|l| is_interop(&l.uri));
    let engine = Engine::new(
        program, a.interner, a.table, a.core, a.outline, a.bodies, a.inferred,
    );
    let mut c = Checks {
        program,
        outline: a.outline,
        engine,
        newer: false,
        functions: HashMap::new(),
        constructors: HashMap::new(),
        fields: HashMap::new(),
        variables: HashMap::new(),
        classes: HashMap::new(),
        cores: HashMap::new(),
        exports: exports::Exports::default(),
        found: Vec::new(),
    };
    c.newer = c.wrapper_takes_a_prototype();
    let index = program.index();
    for &lib in libraries {
        let library = if interop {
            c.collect_marks(lib);
            c.library_marks(lib)
        } else {
            Marks::default()
        };
        let l = lib.0 as usize;
        if interop {
            for &class in &index.library_classes[l] {
                c.class(class, &library);
            }
        }
        for &f in &index.library_functions[l] {
            c.function(f, &library);
        }
        for &v in &index.library_variables[l] {
            c.variable(v, &library);
        }
        if interop {
            c.exported_members(lib);
        }
    }
    if interop {
        // The calls come after every declaration, as in the compiler.
        for &lib in libraries {
            for &unit in &program.library(lib).units {
                c.bodies(unit);
            }
        }
    }
    found.append(&mut c.found);
}

/// Is `file` in one of the `folders` of the SDK's tests that the official
/// compilers let use what is reserved for the SDK
/// (`_allowedTrustTypesTestPatterns`, `_allowedNativeTestPatterns`)?
fn tests_of_the_sdk(file: Option<&Path>, folders: &[&str]) -> bool {
    let Some(file) = file.map(|f| f.to_string_lossy().replace('\\', "/")) else {
        return false;
    };
    (folders.iter())
        .any(|f| (file.match_indices(f)).any(|(at, _)| !file[..at].ends_with("generated_")))
}

/// Is `uri` one of the libraries that declare the annotations?
fn is_interop(uri: &str) -> bool {
    matches!(
        uri,
        "package:js/js.dart" | "dart:_js_annotations" | "dart:js_interop"
    )
}

/// A named parameter: its name, its type and whether it is `required`.
type Named = (String, TypeId, bool);

impl Checks<'_> {
    fn name(&self, s: dartforge_intern::SymbolId) -> &str {
        self.engine.interner.resolve(s)
    }

    fn table(&self) -> &TypeTable {
        self.engine.table
    }

    fn uri(&self, l: LibraryId) -> &str {
        &self.program.library(l).uri
    }

    /// `t` in a message.
    fn text(&self, t: TypeId) -> String {
        let (interner, program) = (self.engine.interner, self.program);
        self.table()
            .format_in_cfe_message(t, interner, program, self.newer)
    }

    fn report(&mut self, unit: UnitId, span: Span, message: impl std::fmt::Display) {
        let error = dartforge_types::codes::LANGUAGE_ERROR;
        self.found
            .push((unit, Diagnostic::new(format!("{error}{message}"), span)));
    }

    /// What the SDK says of a program that it accepts.
    fn warn(&mut self, unit: UnitId, span: Span, message: &str) {
        self.report(unit, span, message);
        if let Some((_, d)) = self.found.last_mut() {
            d.severity = Severity::Warning;
        }
    }

    /// `createJSInteropWrapper` of SDK 3.14 has a second parameter, of the
    /// prototype; the other rules that this SDK changed came with it.
    fn wrapper_takes_a_prototype(&self) -> bool {
        let Some(l) = (self.program.libraries.iter()).find(|l| l.uri == "dart:js_interop") else {
            return false;
        };
        (self.engine.interner.lookup("createJSInteropWrapper"))
            .and_then(|n| l.declared.get(&n)?.getter)
            .is_some_and(|e| match e {
                Element::Function(f) => self.outline.functions[f.0 as usize].parameters.len() > 1,
                _ => false,
            })
    }

    // --- annotations -------------------------------------------------------

    /// The kind of the annotation whose value is of `class`.
    fn annotation_kind(&self, class: ClassId) -> u8 {
        let c = self.program.class(class);
        let uri = self.uri(c.library);
        if uri == "dart:_js_helper" && self.name(c.name) == "Native" {
            return NATIVE;
        }
        if !is_interop(uri) {
            return 0;
        }
        match self.name(c.name) {
            "JS" if uri == "dart:js_interop" => DART_JS,
            "JS" => PACKAGE_JS,
            "_Anonymous" => ANONYMOUS,
            "_StaticInterop" => STATIC,
            "_TrustTypes" => TRUST,
            "JSExport" => EXPORT,
            _ => 0,
        }
    }

    /// Can the call `m` of a constructor be one of the annotations, by what its name
    /// refers to? Only those are evaluated.
    fn may_mark(&self, unit: UnitId, m: &ast::Annotation) -> bool {
        let Some(first) = m.name.first() else {
            return false;
        };
        let element = (self.program.lookup_in_unit(unit, first.sym)).and_then(|b| b.getter);
        let element = match (element, m.name.get(1)) {
            (None | Some(Element::Prefix(..)), Some(second)) => self
                .program
                .lookup_prefixed_in_unit(unit, first.sym, second.sym)
                .and_then(|b| b.getter),
            (e, _) => e,
        };
        match element {
            Some(Element::Class(c)) => self.annotation_kind(c) != 0,
            Some(Element::Typedef(_)) => true,
            _ => false,
        }
    }

    /// The annotations that the value of the constant `v` may be: those of its type, for
    /// a constant of a library, and `JSExport`, which counts by its value, also for a
    /// static one and for one of the type `Object`. The emitters do not know the others
    /// behind these. `override` of the SDK is of the type `Object`, and is none of them.
    fn constant_kinds(&self, v: VariableId) -> u8 {
        let variable = self.program.variable(v);
        let kinds = match variable.node {
            VariableRef::Field { .. } => EXPORT,
            _ => u8::MAX,
        };
        let types = &self.outline.variables[v.0 as usize];
        let Some(t) = types.inferred.or(types.declared_type) else {
            return kinds;
        };
        let Type::Interface { class, .. } = self.table().get(t) else {
            return kinds;
        };
        let c = self.program.class(*class);
        let object = Some(c.library) == self.program.core && self.name(c.name) == "Object";
        if object && !self.program.library(variable.library).is_sdk {
            return EXPORT;
        }
        kinds & self.annotation_kind(*class)
    }

    /// What the annotations `metadata` say of a declaration of `unit`: a member of
    /// `class`, or one of the library.
    fn marks(
        &mut self,
        unit: UnitId,
        class: Option<ClassId>,
        metadata: &[ast::Annotation],
    ) -> Marks {
        let mut out = Marks::default();
        for m in metadata {
            let (program, outline) = (self.program, self.outline);
            let constant = annotated_constant(program, outline, self.table(), unit, class, m);
            let kinds = constant.map_or(u8::MAX, |v| self.constant_kinds(v));
            let value = match constant {
                Some(v) if kinds != 0 => {
                    (self.engine.variable_value(v)).and_then(|c| c.value().cloned())
                }
                None if self.may_mark(unit, m) => self.engine.evaluate_annotation(unit, m),
                _ => None,
            };
            let Some(value) = value else {
                continue;
            };
            let Type::Interface { class, .. } = self.table().get(value.ty) else {
                continue;
            };
            let kind = self.annotation_kind(*class) & kinds;
            out.kinds |= kind;
            let InstanceState::Generic { fields, .. } = &value.state else {
                continue;
            };
            let name = (fields.iter())
                .find(|(key, _)| matches!(key, Field::MemberName(n) if self.name(*n) == "name"));
            let Some(InstanceState::Str(Some(text))) = name.map(|(_, v)| &v.state) else {
                continue;
            };
            let text = String::from_utf16_lossy(text);
            let text = text.split(',').next().unwrap_or("");
            match kind {
                PACKAGE_JS | DART_JS => out.js = text.to_string(),
                EXPORT => out.export = text.to_string(),
                _ => {}
            }
        }
        out
    }

    fn library_marks(&mut self, lib: LibraryId) -> Marks {
        let program = self.program;
        let Some(&unit) = program.library(lib).units.first() else {
            return Marks::default();
        };
        for d in &program.unit(unit).unit.directives {
            if matches!(d.kind, ast::DirectiveKind::Library { .. }) {
                return self.marks(unit, None, &d.metadata);
            }
        }
        Marks::default()
    }

    fn collect_marks(&mut self, lib: LibraryId) {
        let program = self.program;
        for &uid in &program.library(lib).units {
            let unit = program.unit(uid);
            for &did in &unit.unit.declarations {
                let d = unit.ast.decl(did);
                let members: &[ast::MemberId] = match &d.kind {
                    DeclKind::Class(x) => &x.members,
                    DeclKind::Mixin(x) => &x.members,
                    DeclKind::Enum(x) => &x.members,
                    DeclKind::Extension(x) => &x.members,
                    DeclKind::ExtensionType(x) => &x.members,
                    DeclKind::Function(f) => {
                        let marks = self.marks(uid, None, &d.metadata);
                        if marks.kinds != 0 {
                            self.functions.insert((uid, *f), marks);
                        }
                        continue;
                    }
                    DeclKind::Variables(_) => {
                        let marks = self.marks(uid, None, &d.metadata);
                        if marks.kinds != 0 {
                            self.variables.insert((uid, did), marks);
                        }
                        continue;
                    }
                    DeclKind::Typedef(_) => continue,
                };
                let class = program.index().unit_classes[uid.0 as usize]
                    .get(&did)
                    .copied()
                    .or_else(|| {
                        // An `augment class` has the members of the class it is of.
                        let here = DeclRef {
                            unit: uid,
                            decl: did,
                        };
                        let mut of = program.augmentations.iter();
                        of.find(|(_, all)| all.contains(&here)).map(|(&c, _)| c)
                    });
                for &mid in members {
                    let m = unit.ast.member(mid);
                    if m.metadata.is_empty() {
                        continue;
                    }
                    let marks = self.marks(uid, class, &m.metadata);
                    if marks.kinds == 0 {
                        continue;
                    }
                    match &m.kind {
                        MemberKind::Method(f) => {
                            self.functions.insert((uid, *f), marks);
                        }
                        MemberKind::Constructor(_) => {
                            self.constructors.insert((uid, mid), marks);
                        }
                        MemberKind::Field(_) => {
                            self.fields.insert((uid, mid), marks);
                        }
                    }
                }
            }
        }
    }

    fn class_marks(&mut self, c: ClassId) -> Rc<Marks> {
        if let Some(m) = self.classes.get(&c) {
            return m.clone();
        }
        let program = self.program;
        let marks = match program.class(c).decl {
            Some(d) => self.marks(
                d.unit,
                None,
                &program.unit(d.unit).ast.decl(d.decl).metadata,
            ),
            None => Marks::default(),
        };
        let marks = Rc::new(marks);
        self.classes.insert(c, marks.clone());
        marks
    }

    fn function_marks(&self, f: FunctionElementId) -> Marks {
        let f = self.program.function(f);
        if let Some(v) = f.variable {
            return self.variable_marks(v);
        }
        match f.node {
            FunctionRef::Function { unit, function } => self.functions.get(&(unit, function)),
            FunctionRef::Constructor { unit, member } => self.constructors.get(&(unit, member)),
            FunctionRef::None => None,
        }
        .cloned()
        .unwrap_or_default()
    }

    fn variable_marks(&self, v: VariableId) -> Marks {
        match self.program.variable(v).node {
            VariableRef::TopLevel { unit, decl, .. } => self.variables.get(&(unit, decl)),
            VariableRef::Field { unit, member, .. } => self.fields.get(&(unit, member)),
            _ => None,
        }
        .cloned()
        .unwrap_or_default()
    }

    // --- places ------------------------------------------------------------

    fn class_place(&self, c: ClassId) -> (UnitId, Span) {
        let Some(d) = self.program.class(c).decl else {
            return (UnitId(0), Span { start: 0, end: 0 });
        };
        let node = self.program.unit(d.unit).ast.decl(d.decl);
        let span = match &node.kind {
            DeclKind::Class(x) => x.name.span,
            DeclKind::Mixin(x) => x.name.span,
            DeclKind::Enum(x) => x.name.span,
            DeclKind::ExtensionType(x) => x.name.span,
            _ => node.span,
        };
        (d.unit, span)
    }

    fn function_place(&self, f: FunctionElementId) -> Option<(UnitId, Span)> {
        let f = self.program.function(f);
        if let Some(v) = f.variable {
            return self.variable_place(v);
        }
        match f.node {
            FunctionRef::Function { unit, function } => {
                let node = self.program.unit(unit).ast.function(function);
                Some((unit, node.name.map_or(node.span, |n| n.span)))
            }
            FunctionRef::Constructor { unit, member } => {
                let node = self.program.unit(unit).ast.member(member);
                let MemberKind::Constructor(k) = &node.kind else {
                    return Some((unit, node.span));
                };
                let source = &self.program.unit(unit).source;
                let Span { start, end } = k.class_name.span;
                // In `factory C(`, the class name of the node is the keyword.
                if source.get(start..end) == Some("factory") {
                    let rest = &source[end..];
                    let at = end + rest.len() - rest.trim_start().len();
                    let name = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
                    let after = source[at..]
                        .find(|c| !name(c))
                        .map_or(source.len(), |n| at + n);
                    if after > at {
                        return Some((
                            unit,
                            Span {
                                start: at,
                                end: after,
                            },
                        ));
                    }
                }
                Some((unit, k.class_name.span))
            }
            FunctionRef::None => None,
        }
    }

    fn variable_place(&self, v: VariableId) -> Option<(UnitId, Span)> {
        match self.program.variable(v).node {
            VariableRef::TopLevel { unit, decl, index } => {
                match &self.program.unit(unit).ast.decl(decl).kind {
                    DeclKind::Variables(l) => Some((unit, l.variables.get(index)?.name.span)),
                    _ => None,
                }
            }
            VariableRef::Field {
                unit,
                member,
                index,
            } => match &self.program.unit(unit).ast.member(member).kind {
                MemberKind::Field(l) => Some((unit, l.variables.get(index)?.name.span)),
                _ => None,
            },
            _ => None,
        }
    }

    // --- types -------------------------------------------------------------

    /// `getCoreInteropType`: the type of JavaScript that `t` is or wraps.
    fn core(&mut self, t: TypeId) -> Option<Core> {
        let (c, extension) = match *self.table().get(t) {
            Type::ExtensionType { decl, .. } => (decl, true),
            Type::Interface { class, .. } => (class, false),
            _ => return None,
        };
        self.core_of_class(c, extension)
    }

    fn core_of_class(&mut self, c: ClassId, extension: bool) -> Option<Core> {
        if let Some(core) = self.cores.get(&c) {
            return *core;
        }
        // An extension type that wraps itself is an error of its own.
        self.cores.insert(c, None);
        let program = self.program;
        let class = program.class(c);
        let core = if extension {
            if self.uri(class.library) == "dart:js_interop"
                && self.name(class.name).starts_with("JS")
            {
                Some(Core::Js(c))
            } else {
                (class.representation)
                    .and_then(|v| self.outline.variables[v.0 as usize].declared_type)
                    .and_then(|t| self.core(t))
            }
        } else {
            let marks = self.class_marks(c);
            (marks.has(STATIC) || marks.has(NATIVE) && self.is_javascript_object(c))
                .then_some(Core::Class)
        };
        self.cores.insert(c, core);
        core
    }

    /// Is `c` a subclass of `JavaScriptObject`? The typed lists are not.
    fn is_javascript_object(&self, c: ClassId) -> bool {
        let mut next = vec![c];
        let mut seen = HashSet::new();
        while let Some(c) = next.pop() {
            if !seen.insert(c) {
                continue;
            }
            let class = self.program.class(c);
            if self.name(class.name) == "JavaScriptObject"
                && self.uri(class.library) == "dart:_interceptors"
            {
                return true;
            }
            next.extend(class.supertype_class);
            next.extend(&class.interface_classes);
        }
        false
    }

    /// `nonTypeParameterBound`.
    fn bound(&self, mut p: TypeParamId) -> TypeId {
        for _ in 0..64 {
            match *self.table().get(self.table().param(p).bound) {
                Type::TypeParameter { param, .. } => p = param,
                _ => break,
            }
        }
        self.table().param(p).bound
    }

    fn is_external_reference(&self, t: TypeId) -> bool {
        let mut t = t;
        for _ in 0..64 {
            match *self.table().get(t) {
                Type::ExtensionType { decl, .. } => {
                    let c = self.program.class(decl);
                    if self.uri(c.library) == "dart:js_interop"
                        && self.name(c.name) == "ExternalDartReference"
                    {
                        return true;
                    }
                    let representation = (c.representation)
                        .and_then(|v| self.outline.variables[v.0 as usize].declared_type);
                    match representation {
                        Some(r) => t = r,
                        None => return false,
                    }
                }
                Type::TypeParameter { param, .. } => t = self.bound(param),
                _ => return false,
            }
        }
        false
    }

    /// `_isAllowedExternalType`: may `t` cross to JavaScript?
    fn allowed(&mut self, t: TypeId) -> bool {
        let of_parameter = match *self.table().get(t) {
            Type::Void | Type::Null => return true,
            Type::TypeParameter { param, .. } => Some(self.bound(param)),
            _ => None,
        };
        if self.core(of_parameter.unwrap_or(t)).is_some() || self.is_external_reference(t) {
            return true;
        }
        match *self.table().get(t) {
            Type::Interface { class, .. } => {
                let c = self.program.class(class);
                Some(c.library) == self.program.core
                    && matches!(
                        self.name(c.name),
                        "bool" | "num" | "double" | "int" | "String"
                    )
            }
            Type::ExtensionType { .. } => {
                let erased = self.erased(t);
                erased != t && self.allowed(erased)
            }
            _ => false,
        }
    }

    fn erased(&mut self, t: TypeId) -> TypeId {
        let (program, outline) = (self.program, self.outline);
        let representation = |decl: ClassId, args: &[TypeId], table: &mut TypeTable| {
            let v = program.class(decl).representation?;
            let t = outline.variables[v.0 as usize].declared_type?;
            let params = &outline.classes[decl.0 as usize].type_params;
            let map = params.iter().copied().zip(args.iter().copied()).collect();
            Some(dartforge_types::substitute(t, &map, table))
        };
        dartforge_types::erase_extension_type(t, self.engine.table, &representation)
    }

    /// `_disallowedExternalFunctionTypeString`, or `None` when every type may
    /// cross: the function type with each wrong type between asterisks.
    fn wrong_function(
        &mut self,
        ret: TypeId,
        positional: &[TypeId],
        named: &[Named],
    ) -> Option<String> {
        let mut wrong = false;
        let mut show = |c: &mut Self, prefix: String, t: TypeId| {
            let (interner, program) = (c.engine.interner, c.program);
            let text = prefix + &c.table().format_in_kernel(t, interner, program);
            if c.allowed(t) {
                text
            } else {
                wrong = true;
                format!("*{text}*")
            }
        };
        let mut parameters: Vec<String> = positional
            .iter()
            .map(|t| show(self, String::new(), *t))
            .collect();
        if !named.is_empty() {
            let mut named: Vec<&Named> = named.iter().collect();
            named.sort_by(|a, b| a.0.cmp(&b.0));
            let named: Vec<String> = named
                .into_iter()
                .map(|(n, t, required)| {
                    let required = if *required { "required " } else { "" };
                    show(self, format!("{required}{n}: "), *t)
                })
                .collect();
            parameters.push(format!("{{{}}}", named.join(", ")));
        }
        let ret = show(self, String::new(), ret);
        wrong.then(|| format!("{ret} Function({})", parameters.join(", ")))
    }

    // --- classes -----------------------------------------------------------

    fn class(&mut self, id: ClassId, library: &Marks) {
        let program = self.program;
        let c = program.class(id);
        // A synthetic application of a mixin is reported with its class.
        if c.decl
            .is_none_or(|d| program.unit(d.unit).role == UnitRole::Patch)
        {
            return;
        }
        let marks = self.class_marks(id);
        let (unit, span) = self.class_place(id);
        let name = self.name(c.name).to_string();
        if c.kind == ClassKind::ExtensionType {
            if marks.has(PACKAGE_JS) {
                self.report(unit, span, "Extension types should use the '@JS' annotation from 'dart:js_interop' and not from 'package:js'.");
            }
            if marks.has(DART_JS) && self.core_of_class(id, true).is_none() {
                let representation = (c.representation)
                    .and_then(|v| self.outline.variables[v.0 as usize].declared_type)
                    .map_or_else(String::new, |t| self.text(t));
                self.report(unit, span, format!("Extension type '{name}' is marked with a '@JS' annotation, but its representation type is not a valid JS interop type: '{representation}'."));
            }
            return;
        }
        let object = |s: &ClassId| {
            Some(program.class(*s).library) == program.core
                && self.engine.interner.resolve(program.class(*s).name) == "Object"
        };
        // The superclass, and its name: the one of `class B extends A with M`
        // is the class `A with M`, which has no annotation.
        let written = match c.kind {
            ClassKind::Mixin => c.on_classes.first().copied(),
            ClassKind::Enum => None,
            _ => self.written_superclass(id),
        }
        .filter(|s| !object(s));
        let applied = c.kind != ClassKind::MixinApplication && !c.mixin_classes.is_empty();
        let superclass: Option<(String, Marks)> = if applied {
            Some((self.application_name(id), Marks::default()))
        } else if c.kind == ClassKind::Enum {
            Some(("_Enum".to_string(), Marks::default()))
        } else {
            written.map(|s| {
                let marks = (*self.class_marks(s)).clone();
                (self.name(program.class(s).name).to_string(), marks)
            })
        };
        if marks.has(ANY_JS) {
            if !marks.has(ANONYMOUS | STATIC) && global_namespace(library) {
                self.native_conflict(id, &marks, &name, unit, span);
            }
            if let Some((s, m)) = &superclass
                && !m.has(ANY_JS)
            {
                self.report(
                    unit,
                    span,
                    format!("JS interop class '{name}' cannot extend Dart class '{s}'."),
                );
            }
        } else if let Some((s, m)) = &superclass
            && m.has(ANY_JS)
        {
            self.report(
                unit,
                span,
                format!("Dart class '{name}' cannot extend JS interop class '{s}'."),
            );
        }
        // The class `A with M`, visited on its own.
        if applied && let Some(w) = written {
            let m = self.class_marks(w);
            let (s, w) = (
                self.application_name(id),
                self.name(program.class(w).name).to_string(),
            );
            if m.has(ANY_JS) {
                self.report(
                    unit,
                    span,
                    format!("Dart class '{s}' cannot extend JS interop class '{w}'."),
                );
            }
            if m.has(STATIC) {
                self.report(unit, span, non_static(&s, &w));
            }
        }
        let interfaces: Vec<(String, bool)> = (c.interface_classes.iter())
            .map(|i| {
                let marks = self.class_marks(*i);
                (
                    self.name(program.class(*i).name).to_string(),
                    marks.has(STATIC),
                )
            })
            .collect();
        let supertypes = (superclass.iter().map(|(s, m)| (s.clone(), m.has(STATIC))))
            .chain(interfaces)
            .collect::<Vec<_>>();
        if marks.has(STATIC) {
            if !marks.has(ANY_JS) {
                self.report(
                    unit,
                    span,
                    "`@staticInterop` classes should also have the `@JS` annotation.",
                );
            }
            for (s, is_static) in supertypes {
                if !is_static {
                    self.report(unit, span, format!("JS interop class '{name}' has an `@staticInterop` annotation, but has supertype '{s}', which does not."));
                }
            }
        } else {
            if marks.has(DART_JS) {
                self.report(unit, span, "The '@JS' annotation from 'dart:js_interop' can only be used for static interop, either through extension types or '@staticInterop' classes.");
            }
            for (s, is_static) in supertypes {
                if is_static {
                    self.report(unit, span, non_static(&name, &s));
                }
            }
        }
        if marks.has(TRUST) {
            if !tests_of_the_sdk(program.unit(unit).path.as_deref(), &["tests/lib/js"]) {
                self.report(unit, span, format!("JS interop class '{name}' has an `@trustTypes` annotation, but `@trustTypes` is only supported within the sdk."));
            }
            if !marks.has(STATIC) {
                self.report(unit, span, format!("JS interop class '{name}' has an `@trustTypes` annotation, but no `@staticInterop` annotation."));
            }
        }
        // The `_enumToString` that the compiler gives to an enum.
        if c.kind == ClassKind::Enum && marks.has(ANY_JS) {
            self.report(unit, span, NON_EXTERNAL);
        }
    }

    /// The class after `extends`, without the applications of its mixins.
    fn written_superclass(&self, c: ClassId) -> Option<ClassId> {
        let mut s = self.program.class(c).supertype_class?;
        while self.program.class(s).kind == ClassKind::MixinApplication
            && self.program.class(s).decl.is_none()
        {
            s = self.program.class(s).supertype_class?;
        }
        Some(s)
    }

    /// `A with M`, the CFE's name of the superclass of `class B extends A with M`.
    fn application_name(&self, c: ClassId) -> String {
        let class = self.program.class(c);
        let of = |c: ClassId| self.name(self.program.class(c).name);
        let superclass = match class.kind {
            ClassKind::Enum => "_Enum",
            _ => self.written_superclass(c).map_or("Object", of),
        };
        let mixins: Vec<&str> = class.mixin_classes.iter().map(|m| of(*m)).collect();
        format!("{superclass} with {}", mixins.join(", "))
    }

    /// A class that names a class of the browser that `dart:html` and the like
    /// already have.
    fn native_conflict(
        &mut self,
        id: ClassId,
        marks: &Marks,
        name: &str,
        unit: UnitId,
        span: Span,
    ) {
        let library = self.program.library(self.program.class(id).library);
        let version = library.features.version();
        if (version.major, version.minor) < (2, 13) {
            return;
        }
        let mut js = if marks.js.is_empty() { name } else { &marks.js };
        while let Some(rest) = js
            .strip_prefix("self.")
            .or_else(|| js.strip_prefix("window."))
        {
            js = rest;
        }
        let Some(sdk) = self.sdk_lib() else { return };
        let native = native_classes(&sdk);
        if let Some((class, uri)) = native.get(js) {
            self.report(unit, span, format!("Non-static JS interop class '{name}' conflicts with natively supported class '{class}' in '{uri}'."));
        }
    }

    /// The `lib/` of the SDK of the program.
    fn sdk_lib(&self) -> Option<PathBuf> {
        let core = self.program.library(self.program.core?);
        let path = self.program.unit(*core.units.first()?).path.as_ref()?;
        Some(path.parent()?.parent()?.to_path_buf())
    }

    // --- members -----------------------------------------------------------

    /// What an extension is on, when it is a type of JavaScript.
    fn annotatable(&mut self, e: ExtensionId) -> Option<Annotatable> {
        let on = self.outline.extensions[e.0 as usize].on;
        match *self.table().get(on) {
            Type::Interface { class, .. } => {
                let marks = self.class_marks(class);
                (marks.has(ANY_JS | NATIVE)).then(|| Annotatable {
                    typed: marks.has(DART_JS),
                })
            }
            Type::ExtensionType { .. } => self.core(on).map(|_| Annotatable { typed: true }),
            Type::TypeParameter { param, .. } if self.newer => {
                let bound = self.bound(param);
                let interface = matches!(self.table().get(bound), Type::Interface { .. });
                match self.core(bound)? {
                    Core::Class if interface => {
                        let Type::Interface { class, .. } = *self.table().get(bound) else {
                            return None;
                        };
                        Some(Annotatable {
                            typed: self.class_marks(class).has(DART_JS),
                        })
                    }
                    _ => Some(Annotatable { typed: true }),
                }
            }
            _ => None,
        }
    }

    fn function(&mut self, id: FunctionElementId, library: &Marks) {
        let program = self.program;
        let f = program.function(id);
        // The accessors of a variable follow it ([`Checks::variable`]).
        if f.variable.is_some() || f.patched_by.is_some() || f.public_declaration.is_some() {
            return;
        }
        let owner = f.class.map(|c| (c, program.class(c).kind));
        let extension_type = matches!(owner, Some((_, ClassKind::ExtensionType)));
        let class = match owner {
            Some((c, _)) if !extension_type => self.class_marks(c),
            _ => Rc::new(Marks::default()),
        };
        if !f.external && class.kinds == 0 && f.class.is_none() {
            return;
        }
        let Some((unit, span)) = self.function_place(id) else {
            return;
        };
        let marks = self.function_marks(id);
        let in_class = f.class.is_some() && !extension_type;
        if in_class && !class.has(ANY_JS) && marks.has(ANY_JS) {
            self.report(
                unit,
                span,
                "Member has a JS interop annotation but the enclosing class does not.",
            );
        }
        let constructor = matches!(f.kind, FunctionKind::Constructor) && !f.factory;
        if in_class && constructor {
            if class.has(ANY_JS) && !f.external {
                self.report(
                    unit,
                    span,
                    "JS interop classes do not support non-external constructors.",
                );
            }
            if class.has(STATIC) {
                self.report(
                    unit,
                    span,
                    "`@staticInterop` classes should not contain any generative constructors.",
                );
            }
        } else if in_class && !f.static_ && !f.factory {
            if class.has(ANY_JS) && !f.external && !f.abstract_ {
                self.report(unit, span, NON_EXTERNAL);
            }
            if class.has(STATIC) {
                self.static_with_instance(f.class, unit, span);
            }
        }
        if !f.external {
            return;
        }
        if !self.is_interop_member((f.extension, f.class), &marks, &class, library) {
            self.disallowed_external(
                f.class.filter(|_| extension_type),
                f.extension,
                &marks,
                unit,
                span,
            );
            return;
        }
        let data = &self.outline.functions[id.0 as usize];
        let positional: Vec<TypeId> = (data.parameters.iter())
            .filter(|p| p.kind != ParameterKind::Named)
            .map(|p| p.ty)
            .collect();
        let named: Vec<Named> = (data.parameters.iter())
            .filter(|p| p.kind == ParameterKind::Named)
            .map(|p| {
                let n = p.external_name.or(p.name);
                let n = n.map_or_else(String::new, |n| self.name(n).to_string());
                (n, p.ty, p.required)
            })
            .collect();
        if in_class && constructor {
            self.no_named_parameters(id);
            return;
        }
        // An operator only of an extension or an extension type, and only `[]`.
        if f.kind == FunctionKind::Operator {
            let index = matches!(self.name(f.name), "[]" | "[]=");
            if in_class || !index {
                self.report(unit, span, "JS interop types do not support overloading external operator methods, with the exception of '[]' and '[]=' using static interop.");
            }
            if !marks.js.is_empty() {
                self.report(
                    unit,
                    span,
                    "JS interop operator methods cannot be renamed using the '@JS' annotation.",
                );
            }
        }
        let creates = extension_type && f.kind == FunctionKind::Constructor;
        if creates && marks.has(ANY_JS) && self.newer {
            self.report(
                unit,
                span,
                "The '@JS' annotation on an extension type constructor has no effect.",
            );
        }
        let anonymous = in_class && f.factory && class.has(ANONYMOUS);
        if creates && !named.is_empty() || anonymous {
            if let Some(p) = self.parameter_span(id, false) {
                let kind = if anonymous {
                    "@anonymous factories"
                } else {
                    "Object literal constructors"
                };
                self.report(
                    unit,
                    p,
                    format!("{kind} should not contain any positional parameters."),
                );
            }
        } else {
            self.no_named_parameters(id);
        }
        if in_class && (f.static_ || f.factory) && marks.js.contains('.') && !class.has(DART_JS) {
            self.report(
                unit,
                span,
                "JS interop static class members cannot have '.' in their JS name.",
            );
        }
        if let Some(e) = f.extension
            && f.static_
            && self.annotatable(e).is_some()
        {
            self.report(unit, span, "External extension members with the keyword 'static' on JS interop and @Native types are disallowed.");
        }
        if !self.is_typed((f.extension, f.class), &marks, &class, library) {
            return;
        }
        // `_checkNoParamInitializersForStaticInterop`.
        let defaults: Vec<Span> = (self.parameters(id).unwrap_or(&[]).iter())
            .filter(|p| p.default_value.is_some())
            .map(|p| p.name.map_or(p.span, |n| n.span))
            .collect();
        for p in defaults {
            self.warn(
                unit,
                p,
                "Initializers for parameters are ignored on static interop external functions.",
            );
        }
        let returned = data.return_type;
        match f.kind {
            FunctionKind::Getter => self.accessor(returned, unit, span),
            FunctionKind::Setter => {
                if let Some(t) = positional.first() {
                    self.accessor(*t, unit, span);
                }
            }
            _ => {
                if let Some(text) = self.wrong_function(returned, &positional, &named) {
                    self.report(unit, span, format!("External JS interop member contains invalid types in its function signature: '{text}'."));
                }
            }
        }
    }

    fn variable(&mut self, id: VariableId, library: &Marks) {
        let program = self.program;
        let v = program.variable(id);
        let extension_type =
            (v.class).is_some_and(|c| program.class(c).kind == ClassKind::ExtensionType);
        let class = match v.class {
            Some(c) if !extension_type => self.class_marks(c),
            _ => Rc::new(Marks::default()),
        };
        if !v.external && class.kinds == 0 && v.class.is_none() {
            return;
        }
        let Some((unit, span)) = self.variable_place(id) else {
            return;
        };
        let marks = self.variable_marks(id);
        let in_class = v.class.is_some() && !extension_type;
        if in_class && !class.has(ANY_JS) && marks.has(ANY_JS) {
            self.report(
                unit,
                span,
                "Member has a JS interop annotation but the enclosing class does not.",
            );
        }
        if in_class && class.has(STATIC) && !v.static_ {
            self.static_with_instance(v.class, unit, span);
        }
        if !v.external {
            return;
        }
        // An `external` variable is an `external` getter and setter.
        let owner = (v.extension, v.class);
        if !self.is_interop_member(owner, &marks, &class, library) {
            self.disallowed_external(
                v.class.filter(|_| extension_type),
                v.extension,
                &marks,
                unit,
                span,
            );
            return;
        }
        if in_class && v.static_ && marks.js.contains('.') && !class.has(DART_JS) {
            self.report(
                unit,
                span,
                "JS interop static class members cannot have '.' in their JS name.",
            );
        }
        if let Some(e) = v.extension
            && v.static_
            && self.annotatable(e).is_some()
        {
            self.report(unit, span, "External extension members with the keyword 'static' on JS interop and @Native types are disallowed.");
        }
        if self.is_typed(owner, &marks, &class, library) {
            let types = &self.outline.variables[id.0 as usize];
            let t = (types.declared_type.or(types.inferred)).unwrap_or(self.engine.core.dynamic_);
            self.accessor(t, unit, span);
        }
    }

    fn accessor(&mut self, t: TypeId, unit: UnitId, span: Span) {
        if !self.allowed(t) {
            let text = self.text(t);
            self.report(
                unit,
                span,
                format!("External JS interop member contains an invalid type: '{text}'."),
            );
        }
    }

    fn static_with_instance(&mut self, class: Option<ClassId>, unit: UnitId, span: Span) {
        let name = class
            .map_or("", |c| self.name(self.program.class(c).name))
            .to_string();
        self.report(unit, span, format!("JS interop class '{name}' with `@staticInterop` annotation cannot declare instance members."));
    }

    /// `_isJSInteropMember`, of an `external` member.
    fn is_interop_member(
        &mut self,
        owner: (Option<ExtensionId>, Option<ClassId>),
        marks: &Marks,
        class: &Marks,
        library: &Marks,
    ) -> bool {
        match owner {
            (Some(e), _) => self.annotatable(e).is_some(),
            (_, Some(c)) if self.program.class(c).kind == ClassKind::ExtensionType => {
                self.core_of_class(c, true).is_some()
            }
            (_, Some(_)) => class.has(ANY_JS),
            // `dart:js_interop` wants the annotation on each top-level member.
            _ => marks.has(ANY_JS) || library.has(PACKAGE_JS) && !library.has(DART_JS),
        }
    }

    /// Are the types of the interop member checked? Those of `package:js` are not.
    fn is_typed(
        &mut self,
        owner: (Option<ExtensionId>, Option<ClassId>),
        marks: &Marks,
        class: &Marks,
        library: &Marks,
    ) -> bool {
        match owner {
            (Some(e), _) => self.annotatable(e).is_none_or(|a| a.typed),
            (_, Some(c)) if self.program.class(c).kind == ClassKind::ExtensionType => true,
            (_, Some(_)) => class.has(STATIC) && class.has(DART_JS),
            _ => marks.has(DART_JS) || library.has(DART_JS),
        }
    }

    /// `_checkDisallowedExternal`.
    fn disallowed_external(
        &mut self,
        extension_type: Option<ClassId>,
        extension: Option<ExtensionId>,
        marks: &Marks,
        unit: UnitId,
        span: Span,
    ) {
        if tests_of_the_sdk(
            self.program.unit(unit).path.as_deref(),
            &["tests/web/native", "tests/web/internal"],
        ) {
            return;
        }
        if extension.is_some() {
            self.report(unit, span, "JS interop type or @Native type from an SDK web library required for 'external' extension members.");
        } else if extension_type.is_some() {
            self.report(unit, span, "Extension type member is marked 'external', but the representation type of its extension type is not a valid JS interop type.");
        } else if !marks.has(ANY_JS) {
            self.report(unit, span, "Only JS interop members may be 'external'.");
        }
    }

    /// The written parameters of `f`.
    fn parameters(&self, f: FunctionElementId) -> Option<&[ast::Parameter]> {
        let program = self.program;
        match program.function(f).node {
            FunctionRef::Function { unit, function } => {
                (program.unit(unit).ast.function(function).parameters).as_deref()
            }
            FunctionRef::Constructor { unit, member } => {
                match &program.unit(unit).ast.member(member).kind {
                    MemberKind::Constructor(k) => Some(&k.parameters),
                    _ => None,
                }
            }
            FunctionRef::None => None,
        }
    }

    /// The name of the first parameter of `f`, named or positional.
    fn parameter_span(&self, f: FunctionElementId, named: bool) -> Option<Span> {
        (self.parameters(f)?.iter())
            .find(|p| (p.kind == ParameterKind::Named) == named)
            .map(|p| p.name.map_or(p.span, |n| n.span))
    }

    fn no_named_parameters(&mut self, f: FunctionElementId) {
        if let Some(span) = self.parameter_span(f, true)
            && let Some((unit, _)) = self.function_place(f)
        {
            self.report(unit, span, "Named parameters for JS interop functions are only allowed in object literal constructors or @anonymous factories.");
        }
    }

    // --- bodies ------------------------------------------------------------

    fn bodies(&mut self, unit: UnitId) {
        let program = self.program;
        let Some(body) = self.engine.body.units.get(unit.0 as usize) else {
            return;
        };
        let u = program.unit(unit);
        if u.role == UnitRole::Patch {
            return;
        }
        // The names that refer to a member of interop, and whether each one is
        // what a call calls.
        let mut torn: Vec<(ExprId, FunctionElementId)> = Vec::new();
        let constants = Constants::new(self, unit);
        for (i, e) in u.ast.exprs.iter().enumerate() {
            let id = ExprId(i as u32);
            if let ExprKind::InstanceCreation { ty, .. } = e.kind {
                if let Some(t) = body.get_type(id)
                    && let Type::Interface { class, .. } = *self.table().get(t)
                    && let Some(Resolved::Constructor(f)) = body.get_resolved(id)
                {
                    self.synthetic(*f, class, unit, created_class(program, unit, ty));
                }
                continue;
            }
            let Some(resolved) = body.get_resolved(id) else {
                continue;
            };
            let (f, class) = match resolved {
                Resolved::Element(Element::Function(f))
                | Resolved::ExtensionMember { member: f, .. }
                | Resolved::Member {
                    member: MemberRef::Function(f),
                    ..
                } => (*f, None),
                Resolved::Constructor(f) => (*f, program.function(*f).class),
                Resolved::ForwardedConstructor {
                    application,
                    constructor,
                } => (*constructor, Some(*application)),
                _ => continue,
            };
            if let Some(c) = class {
                for span in self.reference_spans(unit, id, f, &constants) {
                    self.synthetic(f, c, unit, span);
                }
            }
            if program.function(f).external || self.is_special(f) {
                torn.push((id, f));
            }
        }
        let mut patterns: Vec<(ast::PatternId, FunctionElementId)> = Vec::new();
        for (p, r) in &body.field_elements {
            if let Resolved::ExtensionMember { member: f, .. }
            | Resolved::Member {
                member: MemberRef::Function(f),
                ..
            } = r
                && program.function(*f).external
            {
                patterns.push((*p, *f));
            }
        }
        for (p, f) in patterns {
            self.tear_off(f, unit, u.ast.pattern(p).span);
        }
        if torn.is_empty() {
            return;
        }
        let mut called: HashMap<ExprId, ExprId> = HashMap::new();
        for (i, e) in u.ast.exprs.iter().enumerate() {
            if let ExprKind::Call { target, .. } = &e.kind {
                let mut callee = *target;
                while let ExprKind::TypeArguments { target, .. } = u.ast.expr(callee).kind {
                    callee = target;
                }
                called.insert(callee, ExprId(i as u32));
            }
        }
        for (id, f) in torn {
            // The node of a call and the one of its name may both have the
            // function: only a name is torn off.
            if !matches!(
                u.ast.expr(id).kind,
                ExprKind::Identifier(_) | ExprKind::Property { .. } | ExprKind::DotShorthand { .. }
            ) {
                continue;
            }
            match (self.is_special(f), called.get(&id)) {
                (true, call) => {
                    self.special(f, id, call.copied(), unit, self.name_span(unit, id));
                }
                (false, None) => {
                    for span in self.reference_spans(unit, id, f, &constants) {
                        self.tear_off(f, unit, span);
                    }
                }
                (false, Some(_)) => {}
            }
        }
    }

    fn name_span(&self, unit: UnitId, e: ExprId) -> Span {
        let e = self.program.unit(unit).ast.expr(e);
        match &e.kind {
            ExprKind::Property { name, .. } | ExprKind::DotShorthand { name, .. } => name.span,
            _ => e.span,
        }
    }

    /// Where the SDK reports the reference `e` to `f`: a constructor at its class
    /// and anything else at its name; in the value of a local constant, which
    /// Kernel does not keep, at each use of the constant. Nowhere for a
    /// constructor through a generic alias that is more than another name of the
    /// class: its tear-off is a function of the alias.
    fn reference_spans(
        &self,
        unit: UnitId,
        e: ExprId,
        f: FunctionElementId,
        constants: &Constants,
    ) -> Vec<Span> {
        let ast = &self.program.unit(unit).ast;
        let Some(body) = self.engine.body.units.get(unit.0 as usize) else {
            return Vec::new();
        };
        let constructor = matches!(
            self.program.function(f).kind,
            FunctionKind::Constructor | FunctionKind::SyntheticConstructor
        );
        let mut span = self.name_span(unit, e);
        if constructor && let ExprKind::Property { target, .. } = ast.expr(e).kind {
            if let Some(Resolved::Element(Element::Typedef(t))) = body.get_resolved(target) {
                let alias = &self.outline.typedefs[t.0 as usize];
                if !alias.type_params.is_empty() && !alias.proper_rename {
                    return Vec::new();
                }
            }
            let mut class = target;
            while let ExprKind::TypeArguments { target, .. } = ast.expr(class).kind {
                class = target;
            }
            span = self.name_span(unit, class);
        }
        if (constants.compared.iter()).any(|c| contains(*c, span)) {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut left = vec![span];
        while let Some(span) = left.pop() {
            let value = (constants.values.iter())
                .filter(|(value, _)| contains(*value, span))
                .max_by_key(|(value, _)| value.end - value.start);
            match value {
                None => out.push(span),
                // The value itself, and not a part of it, has its own place.
                Some((_, Shown::At(place))) => out.push(*place),
                Some((value, Shown::AtTheUsesOf(name))) => {
                    // A use comes after the value, so that this ends.
                    let mut uses: Vec<Span> = (body.local_declarations.iter())
                        .filter(|(_, declaration)| *declaration == name)
                        .map(|(use_, _)| ast.expr(*use_).span)
                        .filter(|use_| use_.start >= value.end)
                        .collect();
                    // An object or a collection is only looked into once.
                    let whole = self.program.unit(unit).source.get(value.start..value.end);
                    if whole.is_some_and(|text| text.trim_end().ends_with([')', ']', '}'])) {
                        uses.sort_by_key(|u| u.start);
                        uses.truncate(1);
                    }
                    left.extend(uses);
                }
            }
        }
        out
    }

    /// The place of the constant expression `e` in Kernel.
    fn constant_place(&self, unit: UnitId, e: ExprId) -> Span {
        let u = self.program.unit(unit);
        let (ast, source) = (&u.ast, &u.source);
        let node = ast.expr(e);
        // The first `token` from `from` on.
        let token = |from: usize, token: char| {
            let start = source[from..].find(token).map_or(from, |n| from + n);
            Span {
                start,
                end: start + token.len_utf8(),
            }
        };
        match &node.kind {
            ExprKind::Parenthesized(inner) => self.constant_place(unit, *inner),
            ExprKind::Conditional { condition, .. } => token(ast.expr(*condition).span.end, '?'),
            ExprKind::List {
                const_: false,
                type_args,
                ..
            } => token(
                (type_args.last()).map_or(node.span.start, |t| ast.ty(*t).span.end),
                '[',
            ),
            ExprKind::SetOrMap {
                const_: false,
                type_args,
                ..
            } => token(
                (type_args.last()).map_or(node.span.start, |t| ast.ty(*t).span.end),
                '{',
            ),
            ExprKind::InstanceCreation { ty, .. } => created_class(self.program, unit, *ty),
            ExprKind::Call { target, .. } => self.constant_place(unit, *target),
            ExprKind::TypeArguments { target, .. } => self.constant_place(unit, *target),
            ExprKind::Property { target, .. } => {
                let body = self.engine.body.units.get(unit.0 as usize);
                let constructor = match body.and_then(|b| b.get_resolved(e)) {
                    Some(Resolved::Constructor(_) | Resolved::ForwardedConstructor { .. }) => true,
                    Some(Resolved::Element(Element::Function(f))) => matches!(
                        self.program.function(*f).kind,
                        FunctionKind::Constructor | FunctionKind::SyntheticConstructor
                    ),
                    _ => false,
                };
                if constructor {
                    self.constant_place(unit, *target)
                } else {
                    self.name_span(unit, e)
                }
            }
            _ => node.span,
        }
    }

    /// The `x` of `Extension(x)`, when `e` is the application of `extension`.
    /// Inference resolves the member, and not the name of the extension.
    fn extension_argument(
        &self,
        unit: UnitId,
        mut e: ExprId,
        extension: ExtensionId,
    ) -> Option<ExprId> {
        let ast = &self.program.unit(unit).ast;
        while let ExprKind::Parenthesized(inner) = ast.expr(e).kind {
            e = inner;
        }
        let ExprKind::Call { target, arguments } = &ast.expr(e).kind else {
            return None;
        };
        let mut name = *target;
        while let ExprKind::TypeArguments { target, .. } = ast.expr(name).kind {
            name = target;
        }
        let body = self.engine.body.units.get(unit.0 as usize)?;
        let Span { start, end } = self.name_span(unit, name);
        let written = self.program.unit(unit).source.get(start..end)?;
        let same =
            (self.program.extension(extension).name).is_some_and(|n| self.name(n) == written);
        let free = matches!(
            body.get_resolved(name),
            None | Some(Resolved::Element(Element::Extension(_)))
        );
        (same && free).then(|| arguments.args.first().map(|a| a.value))?
    }

    /// The default constructor of a `@staticInterop` class creates nothing.
    fn synthetic(&mut self, f: FunctionElementId, class: ClassId, unit: UnitId, span: Span) {
        if self.program.function(f).kind == FunctionKind::SyntheticConstructor
            && self.class_marks(class).has(STATIC)
        {
            self.report(
                unit,
                span,
                "Synthetic constructors on `@staticInterop` classes can not be used.",
            );
        }
    }

    /// `_checkDisallowedTearoff`.
    fn tear_off(&mut self, id: FunctionElementId, unit: UnitId, span: Span) {
        let program = self.program;
        let f = program.function(id);
        if f.patched_by.is_some()
            || !matches!(
                f.kind,
                FunctionKind::Function | FunctionKind::Constructor | FunctionKind::Operator
            )
        {
            return;
        }
        let kind = if let Some(e) = f.extension {
            if self.annotatable(e).is_none() {
                return;
            }
            "extension interop member"
        } else if let Some(c) = f.class {
            if program.class(c).kind == ClassKind::ExtensionType {
                if self.core_of_class(c, true).is_none() {
                    return;
                }
                "extension type interop member"
            } else if self.class_marks(c).has(STATIC) {
                "@staticInterop member"
            } else {
                return;
            }
        } else {
            let marks = self.marks_of_any(id);
            if !marks.has(DART_JS) && !self.library_marks(f.library).has(DART_JS) {
                return;
            }
            "top-level member"
        };
        let name = match self.name(f.name) {
            "" => "new",
            n => n,
        }
        .to_string();
        self.report(
            unit,
            span,
            format!("Tear-offs of external {kind} '{name}' are disallowed."),
        );
    }

    /// The annotations of a top-level function, also of a library that is not
    /// judged now.
    fn marks_of_any(&mut self, id: FunctionElementId) -> Marks {
        let program = self.program;
        let marks = self.function_marks(id);
        let FunctionRef::Function { unit, function } = program.function(id).node else {
            return marks;
        };
        if marks.kinds != 0 {
            return marks;
        }
        let ast = &program.unit(unit).ast;
        match (ast.decls.iter()).find(|d| matches!(d.kind, DeclKind::Function(f) if f == function))
        {
            Some(d) => self.marks(unit, None, &d.metadata),
            None => marks,
        }
    }

    /// Is `f` one of the functions of the SDK whose calls have their own rules?
    fn is_special(&self, id: FunctionElementId) -> bool {
        let f = self.program.function(id);
        if !self.program.library(f.library).is_sdk {
            return false;
        }
        match (self.uri(f.library), f.extension.is_some()) {
            ("dart:js_interop", true) => {
                matches!(self.name(f.name), "toJS" | "toJSCaptureThis" | "isA")
            }
            ("dart:js_interop", false) => self.name(f.name) == "createJSInteropWrapper",
            ("dart:js_util", false) => matches!(
                self.name(f.name),
                "createDartExport" | "createStaticInteropMock"
            ),
            _ => false,
        }
    }

    /// A use of one of [`Checks::is_special`]: `name` is the expression that
    /// names it, and `call` the call of it.
    fn special(
        &mut self,
        id: FunctionElementId,
        name: ExprId,
        call: Option<ExprId>,
        unit: UnitId,
        span: Span,
    ) {
        let program = self.program;
        let Some(body) = self.engine.body.units.get(unit.0 as usize) else {
            return;
        };
        let f = program.function(id);
        let ast = &program.unit(unit).ast;
        if f.kind == FunctionKind::Getter {
            let of = f.extension.and_then(|e| program.extension(e).name);
            if of.is_none_or(|n| self.name(n) != "FunctionToJSExportedDartFunction") {
                return;
            }
            let ExprKind::Property { target, .. } = ast.expr(name).kind else {
                return;
            };
            if let Some(t) = self.receiver_type(unit, target, f.extension) {
                self.to_js(id, t, unit, span);
            }
            return;
        }
        let Some(call) = call else {
            if self.name(f.name) == "isA" {
                self.report(unit, span, "'isA' can't be torn off.");
            }
            return;
        };
        let ExprKind::Call { arguments, .. } = &ast.expr(call).kind else {
            return;
        };
        let types: Vec<TypeId> = (body.instantiation(arguments.span.start))
            .map(<[TypeId]>::to_vec)
            .unwrap_or_else(|| {
                (arguments.type_args.iter())
                    .filter_map(|t| body.annotation_types.get(t).copied())
                    .collect()
            });
        match (self.name(f.name), &types[..]) {
            ("isA", [t]) => self.is_a(*t, unit, span),
            ("createStaticInteropMock", [mocked, dart]) => {
                self.mock(*mocked, *dart, unit, span);
            }
            ("createJSInteropWrapper" | "createDartExport", [dart]) => {
                self.exportable(*dart, unit, span);
            }
            _ => {}
        }
    }

    /// The type of the receiver of a member of `extension`: of `e`, or of the
    /// argument of `Extension(e)`. After `?.` it is not null.
    fn receiver_type(
        &mut self,
        unit: UnitId,
        e: ExprId,
        extension: Option<ExtensionId>,
    ) -> Option<TypeId> {
        let e = (extension.and_then(|x| self.extension_argument(unit, e, x))).unwrap_or(e);
        let t = self.engine.body.units.get(unit.0 as usize)?.get_type(e)?;
        Some(dartforge_types::non_nullable(t, self.engine.table))
    }

    /// `_checkFunctionToJSCall`.
    fn to_js(&mut self, id: FunctionElementId, t: TypeId, unit: UnitId, span: Span) {
        let conversion = self.name(self.program.function(id).name).to_string();
        let capture = conversion == "toJSCaptureThis";
        // SDK 3.6.2 does not look at `toJSCaptureThis`.
        if capture && !self.newer {
            return;
        }
        let Type::Function {
            type_params,
            ret,
            positional,
            optional,
            named,
            ..
        } = self.table().get(t).clone()
        else {
            let text = self.text(t);
            self.report(unit, span, if self.newer {
                format!("Functions converted via '{conversion}' require a statically known function type, but Type '{text}' is not a precise function type, e.g., `void Function()`.")
            } else {
                format!("`Function.toJS` requires a statically known function type, but Type '{text}' is not a precise function type, e.g., `void Function()`.")
            });
            return;
        };
        let quote = if self.newer { '\'' } else { '`' };
        if !type_params.is_empty() {
            self.report(unit, span, format!("Functions converted via {quote}{conversion}{quote} cannot declare type parameters."));
        }
        if !named.is_empty() {
            self.report(unit, span, format!("Functions converted via {quote}{conversion}{quote} cannot declare named parameters."));
        }
        // A function that returns a future becomes one that returns a promise.
        let mut returned = ret;
        if self.newer
            && let Type::Interface {
                class,
                args,
                nullable: false,
            } = self.table().get(ret).clone()
            && self.uri(self.program.class(class).library) == "dart:async"
            && self.name(self.program.class(class).name) == "Future"
            && let [of] = args[..]
        {
            if !matches!(self.table().get(of), Type::Void) && !self.is_js_any(of) {
                self.report(unit, span, "Calling 'toJS' on a function returning 'Future<T>' requires 'T' to be a subtype of 'JSAny?' or 'void'.");
                return;
            }
            if !optional.is_empty() {
                let text = self.text(ret);
                self.report(unit, span, format!("Functions converted via '{conversion}' that return '{text}' cannot declare optional parameters."));
                return;
            }
            returned = self.engine.core.void_;
        }
        let all: Vec<TypeId> = positional.iter().chain(&optional[..]).copied().collect();
        let named: Vec<Named> = (named.iter())
            .map(|(n, t, required)| (self.name(*n).to_string(), *t, *required))
            .collect();
        if let Some(text) = self.wrong_function(returned, &all, &named) {
            // The text shows the future, which is right.
            let text = if returned == ret {
                text
            } else {
                text.replacen("void", &self.text(ret), 1)
            };
            self.report(unit, span, format!("Function converted via '{conversion}' contains invalid types in its function signature: '{text}'."));
        }
    }

    /// Is `t` a subtype of `JSAny?`?
    fn is_js_any(&mut self, t: TypeId) -> bool {
        let Some(any) = (self.program.libraries.iter())
            .find(|l| l.uri == "dart:js_interop")
            .and_then(|l| {
                let n = self.engine.interner.lookup("JSAny")?;
                match l.declared.get(&n)?.getter? {
                    Element::Class(c) => Some(c),
                    _ => None,
                }
            })
        else {
            return false;
        };
        let any = self.engine.table.intern(Type::ExtensionType {
            decl: any,
            args: Box::new([]),
            nullable: true,
        });
        self.is_subtype(t, any)
    }

    fn is_subtype(&mut self, a: TypeId, b: TypeId) -> bool {
        let core = self.engine.core;
        let mut env = SubtypeEnv::new(self.engine.table, &self.outline.hierarchy, core);
        is_subtype(a, b, &mut env)
    }

    /// The type argument of `isA`.
    fn is_a(&mut self, t: TypeId, unit: UnitId, span: Span) {
        let program = self.program;
        let text = self.text(t);
        let (Type::ExtensionType { decl, .. }, Some(Core::Js(js))) =
            (self.table().get(t).clone(), self.core(t))
        else {
            self.report(unit, span, format!("Type argument '{text}' provided to 'isA' cannot be a type variable and must be an interop extension type that can be determined at compile-time."));
            return;
        };
        let name = self.name(program.class(js).name).to_string();
        if matches!(
            &name[..],
            "JSNumber" | "JSBoolean" | "JSString" | "JSBigInt" | "JSSymbol"
        ) {
            if decl != js {
                self.report(unit, span, format!("Type argument '{text}' wraps primitive JS type '{name}', which is specially handled using 'typeof'."));
            }
            return;
        }
        let literal = program.class(decl).constructors().iter().any(|(_, f)| {
            program.function(*f).external
                && (self.outline.functions[f.0 as usize].parameters.iter())
                    .any(|p| p.kind == ParameterKind::Named)
        });
        if decl != js && literal {
            self.report(unit, span, format!("Type argument '{text}' has an object literal constructor. Because 'isA' uses the type's name or '@JS()' rename, this may result in an incorrect type check."));
        }
    }
}

const NON_EXTERNAL: &str = "This JS interop member must be annotated with `external`. Only factories and static methods can be non-external.";

fn non_static(name: &str, supertype: &str) -> String {
    format!(
        "Class '{name}' does not have an `@staticInterop` annotation, but has supertype '{supertype}', which does."
    )
}

/// Are the names of a library those of the global object?
fn global_namespace(library: &Marks) -> bool {
    library.js.is_empty()
        || library
            .js
            .split('.')
            .all(|p| matches!(p, "self" | "window"))
}

/// The classes of the browser that the libraries of the SDK have, by the name
/// in their `@Native`, with the library: also of a library that the program does
/// not import.
type NativeClasses = BTreeMap<String, (String, &'static str)>;

fn native_classes(sdk: &Path) -> Arc<NativeClasses> {
    const FILES: [(&str, &str); 7] = [
        (
            "_internal/js_runtime/lib/native_typed_data.dart",
            "dart:_native_typed_data",
        ),
        ("html/dart2js/html_dart2js.dart", "dart:html"),
        (
            "indexed_db/dart2js/indexed_db_dart2js.dart",
            "dart:indexed_db",
        ),
        ("svg/dart2js/svg_dart2js.dart", "dart:svg"),
        ("web_audio/dart2js/web_audio_dart2js.dart", "dart:web_audio"),
        ("web_gl/dart2js/web_gl_dart2js.dart", "dart:web_gl"),
        ("web_sql/dart2js/web_sql_dart2js.dart", "dart:web_sql"),
    ];
    static LAST: Mutex<Option<(PathBuf, Arc<NativeClasses>)>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((path, classes)) = &*last
        && path == sdk
    {
        return classes.clone();
    }
    let mut out = BTreeMap::new();
    for (file, uri) in FILES {
        let source = std::fs::read_to_string(sdk.join(file)).unwrap_or_default();
        for part in source.split("\n@Native(").skip(1) {
            let part = part.trim_start();
            let Some(quote) = part.chars().next().filter(|c| matches!(c, '"' | '\'')) else {
                continue;
            };
            let Some((names, rest)) = part[1..].split_once(quote) else {
                continue;
            };
            let mut words = rest.split_whitespace();
            let class = words
                .by_ref()
                .find(|w| *w == "class")
                .and_then(|_| words.next());
            let Some(class) = class else { continue };
            let class = class.split(['<', '{']).next().unwrap_or(class);
            for name in names.split(',') {
                out.insert(name.to_string(), (class.to_string(), uri));
            }
        }
    }
    let out = Arc::new(out);
    *last = Some((sdk.to_path_buf(), out.clone()));
    out
}

/// Where Kernel, which keeps only the value of a constant, shows what is in it.
enum Shown {
    At(Span),
    /// A local constant, by the place of its name in the declaration.
    AtTheUsesOf(usize),
}

/// The constant expressions of a unit that nothing else constant contains, and
/// some that others contain.
struct Constants {
    values: Vec<(Span, Shown)>,
    /// Comparisons, whose value has nothing of what they compare.
    compared: Vec<Span>,
}

impl Constants {
    fn new(checks: &Checks<'_>, unit: UnitId) -> Constants {
        let u = checks.program.unit(unit);
        let (ast, source) = (&u.ast, &u.source);
        let mut values = Vec::new();
        let mut compared = Vec::new();
        let mut value = |e: ExprId| {
            values.push((ast.expr(e).span, Shown::At(checks.constant_place(unit, e))));
        };
        for d in &ast.decls {
            if let DeclKind::Variables(l) = &d.kind
                && l.const_
            {
                (l.variables.iter())
                    .filter_map(|v| v.initializer)
                    .for_each(&mut value);
            }
        }
        for m in &ast.members {
            match &m.kind {
                MemberKind::Field(l) if l.const_ => (l.variables.iter())
                    .filter_map(|v| v.initializer)
                    .for_each(&mut value),
                MemberKind::Constructor(k) => (k.parameters.iter())
                    .filter_map(|p| p.default_value)
                    .for_each(&mut value),
                _ => {}
            }
        }
        for f in &ast.functions {
            (f.parameters.iter().flatten())
                .filter_map(|p| p.default_value)
                .for_each(&mut value);
        }
        for (i, e) in ast.exprs.iter().enumerate() {
            match &e.kind {
                ExprKind::List { const_: true, .. }
                | ExprKind::SetOrMap { const_: true, .. }
                | ExprKind::Record { const_: true, .. }
                | ExprKind::InstanceCreation {
                    keyword: Some(ast::CreationKeyword::Const),
                    ..
                } => value(ExprId(i as u32)),
                ExprKind::Binary {
                    op: ast::BinaryOp::Eq | ast::BinaryOp::NotEq,
                    ..
                }
                | ExprKind::Is { .. } => compared.push(e.span),
                ExprKind::Call { target, .. }
                    if (source.get(ast.expr(*target).span.start..ast.expr(*target).span.end))
                        == Some("identical") =>
                {
                    compared.push(e.span);
                }
                _ => {}
            }
        }
        for v in (ast.local_constants().into_iter()).flat_map(|l| &l.variables) {
            if let Some(e) = v.initializer {
                let uses = Shown::AtTheUsesOf(v.name.span.start);
                values.push((ast.expr(e).span, uses));
            }
        }
        // Outside a constant a comparison has its operands.
        compared.retain(|c| values.iter().any(|(value, _)| contains(*value, *c)));
        for a in dartforge_frontend::parents::all_annotations(ast, &u.unit) {
            let Some(arguments) = &a.arguments else {
                continue;
            };
            // The class comes after the prefix and before the constructor.
            let prefixed = a.name.len() > 1
                && checks
                    .program
                    .prefixes_in_unit(unit)
                    .contains_key(&a.name[0].sym);
            if let Some(class) = a.name.get(usize::from(prefixed)) {
                values.push((arguments.span, Shown::At(class.span)));
            }
        }
        Constants { values, compared }
    }
}

/// Is `inner` a part of `outer`?
fn contains(outer: Span, inner: Span) -> bool {
    outer.start <= inner.start && inner.end <= outer.end
}

/// The name of the class that a creation of `t` creates: without prefix, and
/// without the constructor, which may be a part of the type as written.
fn created_class(program: &Program, unit: UnitId, t: ast::TypeId) -> Span {
    let node = program.unit(unit).ast.ty(t);
    let ast::TypeKind::Named { name, .. } = &node.kind else {
        return node.span;
    };
    let constructor = program.written_constructor(unit, t, None).is_some();
    let class = name.len() - usize::from(constructor && name.len() > 1);
    name[..class].last().map_or(node.span, |n| n.span)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folders_of_the_tests_of_the_sdk() {
        let is = |file: &str| tests_of_the_sdk(Some(Path::new(file)), &["tests/lib/js"]);
        assert!(is("/a/sdk/tests/lib/js/trust_types_test.dart"));
        assert!(is("tests/lib/js/a_test.dart"));
        assert!(!is("/a/generated_tests/lib/js/a_test.dart"));
        assert!(!is("/a/tests/lib/html/a_test.dart"));
        assert!(!tests_of_the_sdk(None, &["tests/lib/js"]));
    }
}
