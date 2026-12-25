//! The refusals of JavaScript interop, on resolved declarations and bodies and
//! before anything is pruned or emitted.
//!
//! A port of what `dart2js` 3.6.2 checks in `package:_js_interop_checks`:
//! `js_interop_checks.dart` ([`declarations`], [`uses`]), `export_checker.dart`
//! ([`exports`]), `static_interop_mock_validator.dart` ([`mock`]) and the
//! refusals of `shared_interop_transformer.dart` ([`uses`]). The texts are the
//! official ones. The two warnings of that package (the ignored value of a
//! class's `@JSExport`, the ignored default of an external parameter) are not
//! given: this compiler has no warnings on the way to JavaScript. Two things
//! differ: `Never?` is `Null` here, and passes as a type of an external member;
//! and an error in a constant has the place where the constant is written, once,
//! while the official visitor also gives those that use it.
//!
//! The pass costs a look at the `external` flag of each function when no
//! library of the program reaches an interop library.

use crate::rejection::{self, Analyzed, CompileError, Found};
use dartforge_diagnostics::{Diagnostic, Span};
use dartforge_elements::model::{
    ClassId, ClassKind, Element, ExtensionId, FunctionElementId, FunctionKind, FunctionRef,
    LibraryId, Program, UnitId, VariableId, VariableRef,
};
use dartforge_frontend::ast::{self, DeclKind, ExprKind, MemberKind, ParameterKind};
use dartforge_types::annotations::annotation_element;
use dartforge_types::const_eval::evaluation::{Ctx, Engine};
use dartforge_types::const_eval::value::{InstanceState, Value};
use dartforge_types::{Type, TypeId};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use std::rc::Rc;

mod declarations;
mod exports;
mod mock;
mod native;
mod text;
mod types;
mod uses;

/// Adds the errors of JavaScript interop to those of the compilation. Only for a
/// JavaScript target: another one gets the errors of the compilation alone.
///
/// ```
/// use dartforge_emit_js::{js_errors, rejection::{Analyzed, CompileError, Found}};
/// let check: fn(&mut Analyzed<'_>, Vec<Found>) -> Vec<CompileError> = js_errors;
/// ```
pub fn js_errors(a: &mut Analyzed<'_>, mut typed: Vec<Found>) -> Vec<CompileError> {
    if a.table.web_target {
        typed.extend(reports(a));
    }
    rejection::errors(a, typed)
}

fn reports(a: &mut Analyzed<'_>) -> Vec<Found> {
    let p = a.program;
    let index = p.index();
    let interop = uses_interop(p);
    let external = |lib: &LibraryId| {
        let functions = &index.library_functions[lib.0 as usize];
        let variables = &index.library_variables[lib.0 as usize];
        functions.iter().any(|&f| p.function(f).external)
            || variables.iter().any(|&v| p.variable(v).external)
    };
    let user = || a.libraries.iter().filter(|l| !p.library(**l).is_sdk);
    if !interop && !user().any(external) {
        return Vec::new();
    }
    let libraries: Vec<LibraryId> = user().copied().collect();
    let eval = Engine::new(
        p, a.interner, a.table, a.core, a.outline, a.bodies, a.inferred,
    );
    let mut check = Check::new(eval);
    for lib in libraries {
        check.library(lib, interop);
    }
    // The front end gives the same error at the same place once.
    let mut seen = HashSet::default();
    let mut reports = check.reports;
    reports.retain(|(u, d)| seen.insert((*u, d.span.start, d.message.clone())));
    reports
}

/// Whether a library of the user reaches one that declares the annotations and
/// the functions checked here: without it, the only thing left to refuse is an
/// `external` function.
fn uses_interop(p: &Program) -> bool {
    let is = |lib: LibraryId| {
        matches!(
            p.library(lib).uri.as_str(),
            "dart:js_interop" | "dart:js_util" | "dart:_js_annotations" | PACKAGE_JS
        )
    };
    p.libraries
        .iter()
        .filter(|l| !l.is_sdk)
        .any(|l| l.imports.iter().any(|i| is(i.library)) || l.exports.iter().any(|e| is(e.library)))
}

/// Declares its own annotation classes, unlike its newer versions.
const PACKAGE_JS: &str = "package:js/js.dart";

/// The annotations `js_interop.dart` looks for.
#[derive(Clone, Copy)]
enum Mark {
    DartJs,
    PackageJs,
    Anonymous,
    StaticInterop,
    TrustTypes,
    Export,
    Native,
}

/// What the annotations of one declaration say about interop.
#[derive(Clone, Default)]
struct Marks {
    dart_js: bool,
    package_js: bool,
    anonymous: bool,
    static_interop: bool,
    trust_types: bool,
    export: bool,
    native: bool,
    /// An annotation without a value here: it may be any of the others.
    unknown: bool,
    js_name: String,
    export_name: String,
}

impl Marks {
    /// `hasJSInteropAnnotation`.
    fn js(&self) -> bool {
        self.dart_js || self.package_js
    }

    fn add(&mut self, mark: Mark, name: Option<String>) {
        match mark {
            Mark::DartJs | Mark::PackageJs => {
                self.dart_js |= matches!(mark, Mark::DartJs);
                self.package_js |= matches!(mark, Mark::PackageJs);
                if let Some(n) = name {
                    self.js_name = n;
                }
            }
            Mark::Export => {
                self.export = true;
                if let Some(n) = name {
                    self.export_name = n;
                }
            }
            Mark::Anonymous => self.anonymous = true,
            Mark::StaticInterop => self.static_interop = true,
            Mark::TrustTypes => self.trust_types = true,
            Mark::Native => self.native = true,
        }
    }
}

/// The value of a constant used as an annotation.
type Constant = Option<Option<(Mark, Option<String>)>>;

struct Check<'a> {
    eval: Engine<'a>,
    /// The annotation classes.
    known: HashMap<ClassId, Mark>,
    constants: HashMap<VariableId, Constant>,
    none: Rc<Marks>,
    classes: HashMap<ClassId, Rc<Marks>>,
    libraries: HashMap<LibraryId, Rc<Marks>>,
    /// The annotated declaration of each function, by unit ([`Check::owners`]).
    owners: HashMap<UnitId, Vec<Owner>>,
    core_types: HashMap<ClassId, Option<types::Core>>,
    allowed: HashMap<TypeId, bool>,
    exports: exports::State,
    mocks: mock::State,
    natives: Option<HashMap<String, (String, String)>>,
    reports: Vec<Found>,
}

/// Where a function's annotations are.
#[derive(Clone, Copy)]
enum Owner {
    None,
    Decl(ast::DeclId),
    Member(ast::MemberId),
}

impl<'a> Check<'a> {
    fn new(eval: Engine<'a>) -> Self {
        let p = eval.program;
        let index = p.index();
        let mut known = HashMap::default();
        for (i, l) in p.libraries.iter().enumerate() {
            let from = match l.uri.as_str() {
                "dart:js_interop" => Some(Mark::DartJs),
                "dart:_js_annotations" | PACKAGE_JS => Some(Mark::PackageJs),
                "dart:_js_helper" => None,
                _ => continue,
            };
            for &c in &index.library_classes[i] {
                let mark = match (eval.interner.resolve(p.class(c).name), from) {
                    ("JS", Some(js)) => js,
                    ("_Anonymous", Some(_)) => Mark::Anonymous,
                    ("_StaticInterop", Some(_)) => Mark::StaticInterop,
                    ("_TrustTypes", Some(_)) => Mark::TrustTypes,
                    ("JSExport", Some(_)) => Mark::Export,
                    ("Native", None) => Mark::Native,
                    _ => continue,
                };
                known.insert(c, mark);
            }
        }
        Check {
            eval,
            known,
            constants: HashMap::default(),
            none: Rc::default(),
            classes: HashMap::default(),
            libraries: HashMap::default(),
            owners: HashMap::default(),
            core_types: HashMap::default(),
            allowed: HashMap::default(),
            exports: exports::State::default(),
            mocks: mock::State::default(),
            natives: None,
            reports: Vec::new(),
        }
    }

    fn library(&mut self, lib: LibraryId, interop: bool) {
        let p = self.eval.program;
        let index = p.index();
        if interop {
            for &c in &index.library_classes[lib.0 as usize] {
                self.class(c);
            }
            self.exported_outside_classes(lib);
        }
        for &f in &index.library_functions[lib.0 as usize] {
            if p.function(f).external {
                self.external(f);
            }
        }
        for &v in &index.library_variables[lib.0 as usize] {
            let field = p.variable(v);
            if field.external && field.static_ && field.extension.is_some() {
                self.static_field(v);
            }
        }
        if interop {
            for &u in &p.library(lib).units {
                self.uses(u);
            }
        }
    }

    fn report(&mut self, unit: UnitId, span: Span, message: impl AsRef<str>) {
        let text = [dartforge_types::codes::LANGUAGE_ERROR, message.as_ref()].concat();
        self.reports.push((Some(unit), Diagnostic::new(text, span)));
    }

    fn name(&self, c: ClassId) -> &'a str {
        self.eval.interner.resolve(self.eval.program.class(c).name)
    }

    fn is_sdk(&self, c: ClassId) -> bool {
        let p = self.eval.program;
        p.library(p.class(c).library).is_sdk
    }

    fn marks(&mut self, u: UnitId, annotations: &[ast::Annotation]) -> Rc<Marks> {
        if annotations.is_empty() {
            return self.none.clone();
        }
        let p = self.eval.program;
        let mut m = Marks::default();
        for ann in annotations {
            let element = annotation_element(p, self.eval.interner, u, ann);
            let found = match element {
                // The constructor called says the class, without evaluating it.
                Some(Element::Class(c)) if ann.arguments.is_some() => {
                    let Some(&mark) = self.known.get(&c) else {
                        continue;
                    };
                    Some(Some((mark, self.argument(u, ann))))
                }
                Some(Element::Variable(v)) if ann.arguments.is_none() => {
                    if Some(p.variable(v).library) == p.core {
                        continue;
                    }
                    match self.constants.get(&v) {
                        Some(known) => known.clone(),
                        None => {
                            let value = self.eval.evaluate_annotation(u, ann);
                            let found = value.map(|v| self.constant(&v));
                            self.constants.insert(v, found.clone());
                            found
                        }
                    }
                }
                _ => {
                    let value = self.eval.evaluate_annotation(u, ann);
                    value.map(|v| self.constant(&v))
                }
            };
            match found {
                Some(Some((mark, name))) => m.add(mark, name),
                Some(None) => {}
                None => m.unknown = true,
            }
        }
        Rc::new(m)
    }

    /// `stringAnnotationValues(…)[0]` of a constructor call: the text up to the
    /// first comma.
    fn argument(&mut self, u: UnitId, ann: &ast::Annotation) -> Option<String> {
        let arg = ann.arguments.as_ref()?.args.first()?;
        let cx = Ctx::simple(u, self.eval.program.unit(u).library);
        let value = self.eval.evaluate(&cx, arg.value, true);
        first_name(&value.value()?.state)
    }

    fn constant(&self, value: &Value) -> Option<(Mark, Option<String>)> {
        let Type::Interface { class, .. } = self.eval.table.get(value.ty) else {
            return None;
        };
        let &mark = self.known.get(class)?;
        let name = match &value.state {
            InstanceState::Generic { fields, .. } => {
                fields.iter().find_map(|(_, v)| first_name(&v.state))
            }
            _ => None,
        };
        Some((mark, name))
    }

    fn class_marks(&mut self, id: ClassId) -> Rc<Marks> {
        let Some(d) = self.eval.program.class(id).decl else {
            return self.none.clone();
        };
        let metadata = &self.eval.ast(d.unit).decl(d.decl).metadata;
        if metadata.is_empty() {
            return self.none.clone();
        }
        if let Some(m) = self.classes.get(&id) {
            return m.clone();
        }
        let m = self.marks(d.unit, metadata);
        self.classes.insert(id, m.clone());
        m
    }

    fn library_marks(&mut self, lib: LibraryId) -> Rc<Marks> {
        if let Some(m) = self.libraries.get(&lib) {
            return m.clone();
        }
        let p = self.eval.program;
        let mut m = self.none.clone();
        for &u in &p.library(lib).units {
            for d in &p.unit(u).unit.directives {
                if matches!(d.kind, ast::DirectiveKind::Library { .. }) {
                    m = self.marks(u, &d.metadata);
                }
            }
        }
        self.libraries.insert(lib, m.clone());
        m
    }

    fn function_marks(&mut self, id: FunctionElementId) -> Rc<Marks> {
        let p = self.eval.program;
        let f = p.function(id);
        let (unit, owner) = match f.node {
            FunctionRef::Function { unit, function } => (unit, self.owner(unit, function)),
            FunctionRef::Constructor { unit, member } => (unit, Owner::Member(member)),
            FunctionRef::None => match f.variable.map(|v| p.variable(v).node) {
                Some(VariableRef::TopLevel { unit, decl, .. }) => (unit, Owner::Decl(decl)),
                Some(VariableRef::Field { unit, member, .. }) => (unit, Owner::Member(member)),
                _ => return self.none.clone(),
            },
        };
        let ast = self.eval.ast(unit);
        match owner {
            Owner::None => self.none.clone(),
            Owner::Decl(d) => self.marks(unit, &ast.decl(d).metadata),
            Owner::Member(m) => self.marks(unit, &ast.member(m).metadata),
        }
    }

    fn owner(&mut self, unit: UnitId, function: ast::FunctionId) -> Owner {
        let ast = self.eval.ast(unit);
        let owners = self.owners.entry(unit).or_insert_with(|| {
            let mut owners = vec![Owner::None; ast.functions.len()];
            for (i, d) in ast.decls.iter().enumerate() {
                if let DeclKind::Function(f) = d.kind {
                    owners[f.0 as usize] = Owner::Decl(ast::DeclId(i as u32));
                }
            }
            for (i, m) in ast.members.iter().enumerate() {
                if let MemberKind::Method(f) = m.kind {
                    owners[f.0 as usize] = Owner::Member(ast::MemberId(i as u32));
                }
            }
            owners
        });
        owners[function.0 as usize]
    }
}

fn first_name(state: &InstanceState) -> Option<String> {
    let InstanceState::Str(Some(s)) = state else {
        return None;
    };
    let text = String::from_utf16_lossy(s);
    Some(text.split(',').next().unwrap_or_default().to_owned())
}
