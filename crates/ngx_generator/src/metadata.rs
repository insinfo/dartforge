//! The metadata of components, directives, pipes and injectables.

use std::sync::{Arc, LazyLock, OnceLock};

use regex::Regex;

use crate::compat::is_host_element_type;
use crate::diagnostics::Problem;
use crate::initializer_checks::{early_reads, misplaced_calls};
use crate::names::{
    self, TypeParameter, instantiate_to_bounds, mentions, parse_type_parameters,
    split_type_arguments, split_type_name, trim,
};
use crate::program::{ClassRef, DeclarationKind, Library, Program, ProgramError};
use crate::scanner::lexer::{Tk, tokenize};
use crate::scanner::{
    Annotation, Arguments, ClassInfo, ClassKind, ConstExpr, ExprKind, MethodKind, Parameter,
    Variable,
};
use crate::selector::CssSelector;

/// How an input is declared.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InputKind {
    Field,
    Setter,
    Signal,
    Model,
}

/// An input of a directive.
#[derive(Clone, Debug)]
pub struct InputMeta {
    pub class_property_name: String,
    pub binding_property_name: String,
    pub kind: InputKind,
    pub required: bool,
    pub ty: Option<String>,
    /// The source of the `transform:` function.
    pub transform_source: Option<String>,
    /// The file whose source `transform_source` is: that of the class that
    /// declares the input, which may be a superclass of another library.
    pub transform_unit: Option<Arc<Library>>,
    pub transform_input_type: Option<String>,
}

impl InputMeta {
    /// Whether the input is an input signal or a model.
    pub fn is_signal(&self) -> bool {
        matches!(self.kind, InputKind::Signal | InputKind::Model)
    }

    /// Whether writing the input applies the `transform:` of its annotation.
    /// Signal inputs apply their own.
    pub fn has_decorator_transform(&self) -> bool {
        !self.is_signal() && self.transform_source.is_some()
    }

    /// What follows the class name in the generated constant that holds the
    /// `transform:` function, which may be named only in its own library.
    pub fn transform_constant(&self) -> String {
        format!("NgTransform${}", self.class_property_name)
    }
}

/// An input that constrains a type parameter of its directive.
#[derive(Clone, Debug)]
pub struct TypeCtorInput {
    /// The index of the input.
    pub input: usize,
    pub parameter: String,
    pub ty: String,
    pub bound_type: Option<String>,
}

impl TypeCtorInput {
    /// The parameter that carries the bound of the type parameter.
    pub fn bound_parameter(&self) -> String {
        format!("{}$bound", self.parameter)
    }
}

/// How an output is declared.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OutputKind {
    EmitterRef,
    Model,
    Stream,
}

/// An output of a directive.
#[derive(Clone, Debug)]
pub struct OutputMeta {
    pub class_property_name: String,
    pub binding_property_name: String,
    pub kind: OutputKind,
}

/// String pairs in insertion order; setting a key again keeps its place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OrderedMap(pub Vec<(String, String)>);

impl OrderedMap {
    /// Sets `key` to `value`.
    pub fn set(&mut self, key: &str, value: String) {
        match self.0.iter_mut().find(|(k, _)| k == key) {
            Some(e) => e.1 = value,
            None => self.0.push((key.to_string(), value)),
        }
    }

    /// The value of `key`.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }
}

/// The host bindings of a directive.
#[derive(Clone, Debug, Default)]
pub struct HostMeta {
    pub attributes: OrderedMap,
    pub properties: OrderedMap,
    pub listeners: OrderedMap,
}

impl HostMeta {
    /// Whether there is nothing to bind.
    pub fn is_empty(&self) -> bool {
        self.attributes.0.is_empty() && self.properties.0.is_empty() && self.listeners.0.is_empty()
    }

    /// Adds an entry of `host`. The classes and styles of a superclass are kept
    /// when `merges`; later styles win.
    fn add(&mut self, key: &str, value: &str, merges: bool) {
        let bracketed = |open, close| {
            key.strip_prefix(open)
                .and_then(|k: &str| k.strip_suffix(close))
        };
        if let Some(k) = bracketed('[', ']') {
            self.properties.set(k, value.to_string());
        } else if let Some(k) = bracketed('(', ')') {
            self.listeners.set(k, value.to_string());
        } else {
            let inherited = self
                .attributes
                .get(key)
                .filter(|_| merges && matches!(key, "class" | "style"));
            let value = match inherited {
                None => value.to_string(),
                Some(inherited) if key == "style" => format!("{inherited};{value}"),
                Some(inherited) => {
                    let mut names: Vec<&str> = Vec::new();
                    for list in [inherited, value] {
                        for n in SPACES.split(trim(list)) {
                            if !names.contains(&n) {
                                names.push(n);
                            }
                        }
                    }
                    names.join(" ")
                }
            };
            self.attributes.set(key, value);
        }
    }
}

/// What a query looks for.
#[derive(Clone, Debug)]
pub enum Predicate {
    /// Template reference names.
    References(Vec<String>),
    /// The source of a type or token.
    Type(String),
}

/// A view or content query.
#[derive(Clone, Debug)]
pub struct QueryMeta {
    /// The file of the class that declares the query: the locator and the `read`
    /// token are in its source.
    pub unit: Arc<Library>,
    pub property_name: String,
    pub predicate: Predicate,
    pub first: bool,
    pub descendants: bool,
    pub is_signal: bool,
    pub read: Option<String>,
    pub is_static: bool,
    pub emit_distinct_changes_only: bool,
    pub member_type: Option<String>,
}

/// How the AngularDart dialect creates a dependency.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CompatDependencyKind {
    HostElement,
    ComponentLoader,
    Injector,
}

/// A constructor parameter created by dependency injection.
#[derive(Clone, Debug)]
pub struct DependencyMeta {
    pub token: String,
    /// The file whose source the token is, when it is not that of the
    /// constructor: the type of a `super.x` parameter is in the library of the
    /// superclass.
    pub unit: Option<Arc<Library>>,
    pub name: String,
    pub is_named: bool,
    pub optional: bool,
    pub is_self: bool,
    pub skip_self: bool,
    pub host: bool,
    pub attribute_name: Option<String>,
    pub compat_kind: Option<CompatDependencyKind>,
    pub token_value: bool,
}

/// What every annotated class has.
#[derive(Clone)]
pub struct ClassMeta {
    /// The library that holds the class.
    pub library: Arc<Library>,
    /// The class and the file that declares it.
    pub class: ClassRef,
    /// The constructor dependencies, or `None` when there is no usable constructor.
    pub deps: Option<Vec<DependencyMeta>>,
}

impl ClassMeta {
    fn new(unit: &Arc<Library>, index: usize) -> Self {
        ClassMeta {
            library: unit.owner(),
            class: ClassRef {
                unit: Arc::clone(unit),
                index,
            },
            deps: None,
        }
    }

    /// The scanned class.
    pub fn info(&self) -> &ClassInfo {
        self.class.info()
    }

    /// The name of the class.
    pub fn name(&self) -> &str {
        &self.info().name
    }

    /// The file that declares the class.
    pub fn unit(&self) -> &Arc<Library> {
        &self.class.unit
    }

    /// The name of the type in generated code; generic classes get an alias.
    pub fn type_name(&self) -> String {
        if self.info().type_parameters.is_some() {
            format!("{}NgType", self.name())
        } else {
            self.name().to_string()
        }
    }

    /// The type arguments that instantiate the class to its bounds.
    pub fn instantiated_type_arguments(&self) -> Option<String> {
        instantiate_to_bounds(self.info().type_parameters.as_deref())
    }
}

/// How a template guard narrows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TemplateGuardKind {
    Binding,
    Invocation,
}

/// The lifecycle interfaces a directive implements.
#[derive(Clone, Copy, Debug, Default)]
pub struct Lifecycle {
    pub any: bool,
    pub on_changes: bool,
    pub on_init: bool,
    pub do_check: bool,
    /// Whether a hook runs after the content or the view, or when the view is destroyed.
    pub post_order: bool,
}

/// A string literal in the source and where it starts and ends.
#[derive(Clone, Debug)]
pub struct Literal {
    pub value: String,
    pub offset: usize,
    pub end: usize,
}

/// View encapsulation modes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Encapsulation {
    Emulated,
    None,
    ShadowDom,
    ExperimentalIsolatedShadowDom,
}

impl Encapsulation {
    /// The name of the Dart enum value.
    pub fn name(self) -> &'static str {
        match self {
            Encapsulation::Emulated => "emulated",
            Encapsulation::None => "none",
            Encapsulation::ShadowDom => "shadowDom",
            Encapsulation::ExperimentalIsolatedShadowDom => "experimentalIsolatedShadowDom",
        }
    }

    /// Whether the view renders into a shadow root.
    pub fn is_shadow(self) -> bool {
        matches!(
            self,
            Encapsulation::ShadowDom | Encapsulation::ExperimentalIsolatedShadowDom
        )
    }
}

/// What a component allows its template to use besides the DOM schema.
#[derive(Clone, Copy, Debug, Default)]
pub struct Schemas {
    /// `customElementsSchema`: elements with a dash in their names, and any of
    /// their properties.
    pub custom_elements: bool,
    /// `noErrorsSchema`: everything.
    pub no_errors: bool,
}

/// What only components have.
pub struct ComponentMeta {
    pub template: Option<Literal>,
    pub template_url: Option<String>,
    pub styles: Vec<Literal>,
    pub style_urls: Vec<String>,
    pub imports: Vec<ConstExpr>,
    /// Where the list of `imports` starts.
    pub imports_offset: Option<usize>,
    /// The names that the template can use besides the members of the class.
    pub exports: Vec<String>,
    pub view_providers_source: Option<String>,
    pub view_providers_expr: Option<ConstExpr>,
    pub animations_source: Option<String>,
    pub on_push: bool,
    pub encapsulation: Encapsulation,
    pub preserve_whitespaces: bool,
    pub schemas: Schemas,
}

/// A method that an event binding can name without calling it.
#[derive(Clone)]
pub struct InstanceMethod {
    pub name: String,
    pub takes_event: bool,
    /// The type of the event, when the generated library can name it.
    pub event_type: Option<String>,
}

/// An entry of `hostDirectives`: `Dir` or
/// `HostDirective(Dir, inputs: [...], outputs: [...])`.
#[derive(Clone)]
pub struct HostDirectiveConfig {
    /// The file that declares the entry, whose scope names the directive.
    pub unit: Arc<Library>,
    /// Where the entry starts.
    pub offset: usize,
    /// The directive class.
    pub directive: ConstExpr,
    /// The exposed name of each public name.
    pub inputs: OrderedMap,
    /// The exposed name of each public name.
    pub outputs: OrderedMap,
}

/// A component or directive.
pub struct DirectiveMeta {
    pub class: ClassMeta,
    pub component: Option<ComponentMeta>,
    pub is_compat: bool,
    pub visibility_all: bool,
    pub selector: Option<String>,
    pub export_as: Vec<String>,
    pub inputs: Vec<InputMeta>,
    pub outputs: Vec<OutputMeta>,
    pub host: HostMeta,
    pub view_queries: Vec<QueryMeta>,
    pub content_queries: Vec<QueryMeta>,
    pub providers_source: Option<String>,
    pub providers_expr: Option<ConstExpr>,
    /// The entries of `hostDirectives`, after those of the annotated superclasses.
    pub host_directives: Vec<HostDirectiveConfig>,
    /// The nearest annotated superclass of a component that declares
    /// `animations`, with its library.
    pub animated_superclass: Option<(Arc<Library>, String)>,
    /// The instance methods, its own and the inherited ones.
    pub instance_methods: Vec<InstanceMethod>,
    /// The fields and getters that hold a signal, as far as their
    /// declarations tell.
    pub signal_members: Vec<String>,
    pub lifecycle: Lifecycle,
    pub is_control_directive: bool,
    pub control_pass_through_input: Option<String>,
    pub has_control_update: bool,
    /// The non-nullable context members of `ngTemplateContextGuard`.
    pub context_guard: Option<Vec<String>>,
    pub template_guards: Vec<(String, TemplateGuardKind)>,
    type_ctor_inputs: OnceLock<Vec<TypeCtorInput>>,
}

impl DirectiveMeta {
    fn new(class: ClassMeta, is_compat: bool) -> Self {
        DirectiveMeta {
            class,
            component: None,
            is_compat,
            visibility_all: false,
            selector: None,
            export_as: Vec::new(),
            inputs: Vec::new(),
            outputs: Vec::new(),
            host: HostMeta::default(),
            view_queries: Vec::new(),
            content_queries: Vec::new(),
            providers_source: None,
            providers_expr: None,
            host_directives: Vec::new(),
            animated_superclass: None,
            instance_methods: Vec::new(),
            signal_members: Vec::new(),
            lifecycle: Lifecycle::default(),
            is_control_directive: false,
            control_pass_through_input: None,
            has_control_update: false,
            context_guard: None,
            template_guards: Vec::new(),
            type_ctor_inputs: OnceLock::new(),
        }
    }

    /// The name of the class.
    pub fn name(&self) -> &str {
        self.class.name()
    }

    /// Whether this is a component.
    pub fn is_component(&self) -> bool {
        self.component.is_some()
    }

    /// The inputs that infer the type arguments of the class.
    pub fn type_ctor_inputs(&self) -> &[TypeCtorInput] {
        self.type_ctor_inputs.get_or_init(|| {
            let Some(params) = parse_type_parameters(self.class.info().type_parameters.as_deref())
            else {
                return Vec::new();
            };
            let names: Vec<&str> = params.iter().map(|p| p.name.as_str()).collect();
            let mut out: Vec<TypeCtorInput> = Vec::new();
            let mut seen: Vec<&str> = Vec::new();
            for (index, i) in self.inputs.iter().enumerate() {
                if seen.contains(&i.class_property_name.as_str()) {
                    continue;
                }
                seen.push(&i.class_property_name);
                let Some(ty) = self.input_write_type(i).filter(|t| mentions(t, &names)) else {
                    continue;
                };
                let mut param = trim(&ty);
                if let Some(p) = param.strip_suffix('?') {
                    param = trim(p);
                }
                let bound = params
                    .iter()
                    .rfind(|p: &&TypeParameter| p.name == param)
                    .and_then(|p| p.bound.as_ref());
                let bound_type = bound
                    .filter(|b| mentions(b, &names))
                    .map(|b| format!("{b}?"));
                out.push(TypeCtorInput {
                    input: index,
                    parameter: i.class_property_name.clone(),
                    ty,
                    bound_type,
                });
            }
            out
        })
    }

    fn input_write_type(&self, i: &InputMeta) -> Option<String> {
        let info = self.class.info();
        if i.is_signal() {
            if i.transform_source.is_some() {
                return i.transform_input_type.clone();
            }
            if i.ty.is_some() {
                return i.ty.clone();
            }
            let f = info
                .fields
                .iter()
                .find(|f| f.name == i.class_property_name && !f.is_static)?;
            let declared = f.ty.as_deref()?;
            let lt = declared.find('<')?;
            let inner = declared.trim_end().strip_suffix('>')?.get(lt + 1..)?;
            let base = trim(declared[..lt].rsplit('.').next().unwrap_or(""));
            let args = split_type_arguments(inner);
            return match (base, args.len()) {
                ("InputSignalWithTransform", 2) => Some(args[1].to_string()),
                ("InputSignal" | "ModelSignal", 1) => Some(args[0].to_string()),
                _ => None,
            };
        }
        if i.transform_source.is_some() {
            return None;
        }
        if i.ty.is_some() {
            return i.ty.clone();
        }
        if let Some(f) = info
            .fields
            .iter()
            .find(|f| f.name == i.class_property_name && !f.is_static)
        {
            return f.ty.clone();
        }
        info.methods
            .iter()
            .find(|m| {
                m.name == i.class_property_name
                    && !m.is_static
                    && m.kind == MethodKind::Setter
                    && !m.parameters.is_empty()
            })
            .and_then(|m| m.parameters[0].ty.clone())
    }

    /// The input bound as `name`.
    pub fn input_by_binding(&self, name: &str) -> Option<&InputMeta> {
        self.inputs.iter().find(|i| i.binding_property_name == name)
    }

    /// The output bound as `name`.
    pub fn output_by_binding(&self, name: &str) -> Option<&OutputMeta> {
        self.outputs
            .iter()
            .find(|o| o.binding_property_name == name)
    }

    /// Whether the value of an input can be read back: not a setter alone.
    pub fn is_readable(&self, i: &InputMeta) -> bool {
        let info = self.class.info();
        i.kind != InputKind::Setter
            || info
                .methods
                .iter()
                .any(|m| m.name == i.class_property_name && m.kind == MethodKind::Getter)
            || info.fields.iter().any(|f| f.name == i.class_property_name)
    }

    /// This directive as applied by a host that exposes only `inputs` and
    /// `outputs`: the other ones are removed and the exposed ones renamed.
    pub fn exposing(&self, inputs: &OrderedMap, outputs: &OrderedMap) -> DirectiveMeta {
        let mut m = DirectiveMeta {
            visibility_all: self.visibility_all,
            selector: self.selector.clone(),
            export_as: self.export_as.clone(),
            host: self.host.clone(),
            view_queries: self.view_queries.clone(),
            content_queries: self.content_queries.clone(),
            providers_source: self.providers_source.clone(),
            providers_expr: self.providers_expr.clone(),
            host_directives: self.host_directives.clone(),
            instance_methods: self.instance_methods.clone(),
            signal_members: self.signal_members.clone(),
            lifecycle: self.lifecycle,
            is_control_directive: self.is_control_directive,
            control_pass_through_input: self.control_pass_through_input.clone(),
            has_control_update: self.has_control_update,
            context_guard: self.context_guard.clone(),
            ..DirectiveMeta::new(self.class.clone(), self.is_compat)
        };
        for i in &self.inputs {
            let Some(name) = inputs.get(&i.binding_property_name) else {
                continue;
            };
            m.inputs.push(InputMeta {
                binding_property_name: name.to_string(),
                ..i.clone()
            });
            let guard = self
                .template_guards
                .iter()
                .find(|(n, _)| *n == i.binding_property_name);
            if let Some((_, kind)) = guard {
                set_template_guard(&mut m, name, *kind);
            }
        }
        for o in &self.outputs {
            if let Some(name) = outputs.get(&o.binding_property_name) {
                m.outputs.push(OutputMeta {
                    binding_property_name: name.to_string(),
                    ..o.clone()
                });
            }
        }
        m
    }

    /// Whether the class extends or mixes in another one.
    pub fn has_parents(&self) -> bool {
        self.class.info().superclass.is_some() || !self.class.info().mixins.is_empty()
    }
}

/// A pipe.
pub struct PipeMeta {
    pub class: ClassMeta,
    pub pipe_name: String,
    pub pure: bool,
}

/// An injectable service.
pub struct InjectableMeta {
    pub class: ClassMeta,
    pub provided_in: Option<String>,
    pub is_compat: bool,
    /// The `use...` argument and its source.
    pub use_source: Option<(&'static str, String)>,
}

/// A variable annotated with `@GenerateInjector`.
pub struct InjectorMeta {
    pub unit: Arc<Library>,
    pub name: String,
    pub providers: ConstExpr,
    pub providers_source: String,
}

/// Everything a library declares for the framework.
#[derive(Default)]
pub struct LibraryMeta {
    pub directives: Vec<Arc<DirectiveMeta>>,
    pub pipes: Vec<Arc<PipeMeta>>,
    pub injectables: Vec<InjectableMeta>,
    pub injectors: Vec<InjectorMeta>,
    pub problems: Vec<Problem>,
    /// Names that could not be resolved; any use of the library fails.
    pub fatal: Vec<Problem>,
}

impl LibraryMeta {
    /// Whether no generated library is needed.
    pub fn is_empty(&self) -> bool {
        self.directives.is_empty()
            && self.pipes.is_empty()
            && self.injectables.is_empty()
            && self.injectors.is_empty()
    }
}

/// Whether `uri` is a library of the framework.
pub fn is_framework_library(uri: &str) -> bool {
    uri.starts_with("package:ngx_next/")
}

/// Whether `uri` belongs to the AngularDart dialect of the framework.
pub fn is_compat_library(uri: &str) -> bool {
    uri.starts_with("package:ngx_next/src/compat/")
}

static TEMPLATE_SELECTOR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(^|[\s,>+~(])template\b").expect("the template pattern is valid")
});
static NON_NULL_MEMBER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:[A-Za-z_$](?:(?-u:\w)|\$)*\.)?NonNullInTemplate\s*<")
        .expect("the member pattern is valid")
});

static SPACES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[\s\u{feff}]+").expect("the pattern of spaces is valid"));
/// The types that hold a signal.
static SIGNAL_TYPE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)^(Writable|Model|Input)?Signal(WithTransform)?(<.*>)?$")
        .expect("the signal pattern is valid")
});
/// The functions that return a signal.
static SIGNAL_FUNCTION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"^(signal|computed|linkedSignal|toSignal|viewChildren|contentChildren",
        r"|(model|viewChild|contentChild)(\.required)?",
        r"|input(\.(required|withTransform|requiredWithTransform))?)$"
    ))
    .expect("the function pattern is valid")
});

/// The annotations of which a class can have only one.
const PRIMARY_ANNOTATIONS: [&str; 3] = ["Component", "Directive", "Pipe"];
const QUERY_ANNOTATIONS: [&str; 4] = [
    "ViewChild",
    "ViewChildren",
    "ContentChild",
    "ContentChildren",
];

/// The misuses of the initializer functions in a library without annotations.
/// [`extract`] reports those of the others.
pub(crate) fn check_initializers(program: &Program, library: &Arc<Library>) -> Vec<Problem> {
    let mut x = Extractor {
        program,
        meta: LibraryMeta::default(),
    };
    x.check_initializers(library);
    for part in program.parts_of(library) {
        x.check_initializers(&part);
    }
    x.meta.problems.append(&mut x.meta.fatal);
    x.meta.problems
}

/// Reads the metadata of a library and its parts.
pub fn extract(program: &Program, library: &Arc<Library>) -> LibraryMeta {
    let mut x = Extractor {
        program,
        meta: LibraryMeta::default(),
    };
    x.unit(library);
    for part in program.parts_of(library) {
        x.unit(&part);
    }
    x.meta
}

/// The constructor that a provider calls and its dependencies.
pub struct ProvidedClass {
    /// The name of the constructor.
    pub constructor: Option<String>,
    pub deps: Vec<DependencyMeta>,
}

fn with_extractor<T>(
    program: &Program,
    problems: &mut Vec<Problem>,
    f: impl FnOnce(&mut Extractor<'_>) -> T,
) -> T {
    let mut x = Extractor {
        program,
        meta: LibraryMeta::default(),
    };
    let out = f(&mut x);
    problems.append(&mut x.meta.problems);
    problems.append(&mut x.meta.fatal);
    out
}

/// How a provider of the AngularDart dialect creates a class.
pub fn provided_class(
    program: &Program,
    class: &ClassRef,
    problems: &mut Vec<Problem>,
) -> Option<ProvidedClass> {
    let (c, unit) = (class.info(), &class.unit);
    let is_abstract = c.is_abstract();
    let fail = |message: &str, problems: &mut Vec<Problem>| {
        problems.push(Problem::error(
            unit,
            c.offset,
            format!("{}: {message}", c.name),
        ));
        None
    };
    if c.constructors.is_empty() {
        if is_abstract {
            return fail("cannot create an abstract class", problems);
        }
        return Some(ProvidedClass {
            constructor: None,
            deps: Vec::new(),
        });
    }
    let public = |n: &Option<String>| n.as_ref().is_some_and(|n| !n.starts_with('_'));
    let ctor = c
        .constructors
        .iter()
        .rfind(|k| k.name.is_none())
        .filter(|k| k.is_factory || !is_abstract)
        .or_else(|| c.constructors.iter().find(|k| public(&k.name)));
    let Some(ctor) = ctor else {
        return fail("no public constructor", problems);
    };
    let deps = with_extractor(program, problems, |x| {
        x.parameter_deps(unit, &c.name, &ctor.parameters, Some(c), true, true)
    })?;
    Some(ProvidedClass {
        constructor: ctor.name.clone(),
        deps,
    })
}

/// The dependencies of a function that a provider of the AngularDart dialect calls.
pub fn provided_function(
    program: &Program,
    unit: &Arc<Library>,
    name: &str,
    parameters: &[Parameter],
    problems: &mut Vec<Problem>,
) -> Option<Vec<DependencyMeta>> {
    with_extractor(program, problems, |x| {
        x.parameter_deps(unit, name, parameters, None, true, true)
    })
}

struct Extractor<'a> {
    program: &'a Program,
    meta: LibraryMeta,
}

fn source<'a>(lib: &'a Library, e: &ConstExpr) -> &'a str {
    &lib.source[e.offset..e.end]
}

fn named_string(args: Option<&Arguments>, name: &str) -> Option<String> {
    args?.get(name)?.as_plain_string().map(str::to_string)
}

fn set_template_guard(m: &mut DirectiveMeta, input: &str, kind: TemplateGuardKind) {
    match m.template_guards.iter_mut().find(|(n, _)| n == input) {
        Some(g) => g.1 = kind,
        None => m.template_guards.push((input.to_string(), kind)),
    }
}

/// Records whether a field or getter holds a signal.
fn signal_member(m: &mut DirectiveMeta, name: &str, ty: Option<&str>, callee: Option<&str>) {
    m.signal_members.retain(|n| n != name);
    let is_signal = match (ty, callee) {
        (Some(ty), _) => SIGNAL_TYPE.is_match(ty),
        (None, callee) => callee.is_some_and(|c| SIGNAL_FUNCTION.is_match(c)),
    };
    if is_signal {
        m.signal_members.push(name.to_string());
    }
}

/// A member of a class, for [`Extractor::check_member`].
struct Member<'a> {
    name: &'a str,
    offset: usize,
    is_static: bool,
    annotations: &'a [Annotation],
    /// The callee of the initializer and its `alias` argument.
    callee: Option<&'a str>,
    alias: Option<String>,
}

/// The members of a class checked so far.
struct MemberChecks<'a> {
    class: &'a str,
    annotation: &'a str,
    meta_inputs: Vec<String>,
    meta_outputs: Vec<String>,
    /// The member bound to each name.
    inputs: OrderedMap,
    outputs: OrderedMap,
}

/// Binds `name` to a member. Fails when another member has the name.
fn bind(bindings: &mut OrderedMap, what: &str, name: &str, member: &str) -> Result<(), String> {
    let result = match bindings.get(name) {
        Some(first) if first != member => Err(format!(
            "{what} '{name}' is bound to both '{first}' and '{member}'."
        )),
        _ => Ok(()),
    };
    bindings.set(name, member.to_string());
    result
}

fn split_binding(s: &str) -> (String, String) {
    let (a, b) = s.split_once(':').unwrap_or((s, s));
    (trim(a).to_string(), trim(b).to_string())
}

fn split_type_args(src: Option<&str>) -> Vec<String> {
    let Some(src) = src else { return Vec::new() };
    let s = trim(src);
    let s = s
        .strip_prefix('<')
        .and_then(|s| s.strip_suffix('>'))
        .unwrap_or(s);
    let mut out: Vec<String> = names::split_top_level(s)
        .into_iter()
        .map(|p| trim(p).to_string())
        .collect();
    if out.last().is_some_and(String::is_empty) {
        out.pop();
    }
    out
}

impl Extractor<'_> {
    fn error(&mut self, lib: &Library, offset: usize, message: impl Into<String>) {
        self.meta
            .problems
            .push(Problem::error(lib, offset, message));
    }

    /// Turns an ambiguous name into a failure of the library.
    fn resolved<T: Default>(&mut self, lib: &Library, r: Result<T, ProgramError>) -> T {
        r.unwrap_or_else(|e| {
            self.meta.fatal.push(Problem::error(lib, 0, e.0));
            T::default()
        })
    }

    fn is_framework(&mut self, lib: &Arc<Library>, a: &Annotation, name: &str) -> bool {
        if a.name != name {
            return false;
        }
        let r = self.program.resolve(lib, name, a.prefix.as_deref());
        self.resolved(lib, r)
            .is_some_and(|d| d.library.uri.starts_with("package:ngx_next/"))
    }

    fn is_compat(&mut self, lib: &Arc<Library>, a: &Annotation) -> bool {
        let r = self.program.resolve(lib, &a.name, a.prefix.as_deref());
        self.resolved(lib, r)
            .is_some_and(|d| is_compat_library(&d.library.uri))
    }

    fn find<'b>(
        &mut self,
        lib: &Arc<Library>,
        annotations: &'b [Annotation],
        name: &str,
    ) -> Option<&'b Annotation> {
        annotations.iter().find(|a| self.is_framework(lib, a, name))
    }

    fn unit(&mut self, lib: &Arc<Library>) {
        for (index, c) in lib.info.classes.iter().enumerate() {
            if c.kind != ClassKind::Class || c.annotations.is_empty() {
                continue;
            }
            let cmp = self.find(lib, &c.annotations, "Component");
            let dir = if cmp.is_none() {
                self.find(lib, &c.annotations, "Directive")
            } else {
                None
            };
            let pipe = self.find(lib, &c.annotations, "Pipe");
            let inj = self.find(lib, &c.annotations, "Injectable");
            let mut primary = c.annotations.iter().filter(|a| {
                PRIMARY_ANNOTATIONS
                    .iter()
                    .any(|n| self.is_framework(lib, a, n))
            });
            if let (Some(_), Some(second)) = (primary.next(), primary.next()) {
                let message = format!("Two incompatible decorators on class {}", c.name);
                self.error(lib, second.offset, message);
            }
            if let Some(a) = cmp.or(dir) {
                let compat = self.is_compat(lib, a);
                let mut m = DirectiveMeta::new(ClassMeta::new(lib, index), compat);
                self.directive(lib, c, a, &mut m, cmp.is_some());
                if cmp.is_some() {
                    m.component = Some(self.component(lib, c, a, compat));
                }
                self.meta.directives.push(Arc::new(m));
            }
            if let Some(a) = pipe {
                let m = self.pipe(lib, c, index, a);
                self.meta.pipes.push(Arc::new(m));
            }
            if let Some(a) = inj {
                let mut class = ClassMeta::new(lib, index);
                if self.is_compat(lib, a) {
                    class.deps = self.deps(lib, c, true);
                    self.meta.injectables.push(InjectableMeta {
                        class,
                        provided_in: None,
                        is_compat: true,
                        use_source: None,
                    });
                    continue;
                }
                let args = a.arguments.as_ref();
                let provided_in = match a.named("providedIn").map(|e| &e.kind) {
                    Some(ExprKind::Null) => None,
                    Some(ExprKind::Str {
                        value,
                        interpolated: false,
                    }) => Some(value.clone()),
                    _ => Some("root".to_string()),
                };
                class.deps = self.deps(lib, c, false);
                let mut use_source: Option<(&'static str, String)> = None;
                for kind in ["useFactory", "useExisting", "useValue", "useClass"] {
                    let Some(e) = args.and_then(|a| a.get(kind)) else {
                        continue;
                    };
                    if use_source.is_some() {
                        self.error(
                            lib,
                            e.offset,
                            "@Injectable() accepts only one of useFactory, useExisting, useValue and useClass",
                        );
                        continue;
                    }
                    use_source = Some((kind, self.exported(lib, e, &c.name, kind)));
                }
                self.meta.injectables.push(InjectableMeta {
                    class,
                    provided_in,
                    is_compat: false,
                    use_source,
                });
            }
        }
        self.check_initializers(lib);
        for v in &lib.info.variables {
            if let Some(a) = self.find(lib, &v.annotations, "GenerateInjector") {
                let Some(providers) = a.positional().first() else {
                    self.error(
                        lib,
                        a.offset,
                        "@GenerateInjector requires a list of providers",
                    );
                    continue;
                };
                let source = self.exported(lib, providers, &v.name, "providers");
                self.meta.injectors.push(InjectorMeta {
                    unit: Arc::clone(lib),
                    name: v.name.clone(),
                    providers: providers.clone(),
                    providers_source: source,
                });
            }
        }
    }

    fn check_initializers(&mut self, lib: &Arc<Library>) {
        if is_framework_library(&lib.uri) {
            return;
        }
        let program = self.program;
        let is_api = |name: &str| matches!(program.resolve(lib, name, None), Ok(Some(d)) if is_framework_library(&d.library.uri));
        let classes = &lib.info.classes;
        let mut found = misplaced_calls(&lib.source, classes, is_api, |c| {
            self.find(lib, &c.annotations, "Component").is_some()
                || self.find(lib, &c.annotations, "Directive").is_some()
        });
        for c in classes {
            found.extend(early_reads(&lib.source, c, is_api));
        }
        for m in found {
            self.error(lib, m.offset, m.message);
        }
    }

    /// Checks the members that the class itself declares.
    fn check_members(&mut self, lib: &Arc<Library>, c: &ClassInfo, a: &Annotation, kind: &str) {
        let declared = |list: &str| -> Vec<String> {
            let names = a.named(list).and_then(ConstExpr::as_list);
            names
                .into_iter()
                .flatten()
                .filter_map(|e| Some(split_binding(e.as_string()?).0))
                .collect()
        };
        let mut members = MemberChecks {
            class: &c.name,
            annotation: kind,
            meta_inputs: declared("inputs"),
            meta_outputs: declared("outputs"),
            inputs: OrderedMap::default(),
            outputs: OrderedMap::default(),
        };
        for f in &c.fields {
            let call = f.initializer_call();
            let member = Member {
                name: &f.name,
                offset: f.offset,
                is_static: f.is_static,
                annotations: &f.annotations,
                callee: call.as_ref().map(|(callee, ..)| callee.as_str()),
                alias: call
                    .as_ref()
                    .and_then(|(_, _, args)| named_string(Some(args), "alias")),
            };
            self.check_member(lib, &mut members, &member);
        }
        for m in c.methods.iter().filter(|m| !m.annotations.is_empty()) {
            let member = Member {
                name: &m.name,
                offset: m.offset,
                is_static: m.is_static,
                annotations: &m.annotations,
                callee: None,
                alias: None,
            };
            self.check_member(lib, &mut members, &member);
        }
    }

    fn check_member(&mut self, lib: &Arc<Library>, c: &mut MemberChecks<'_>, m: &Member<'_>) {
        let name = m.name;
        let base = m.callee.map_or("", |c| c.split('.').next().unwrap_or(""));
        let is_input = matches!(base, "input" | "model");
        let is_output = matches!(base, "output" | "outputFromStream" | "model");
        let is_query = matches!(
            base,
            "viewChild" | "viewChildren" | "contentChild" | "contentChildren"
        );
        let static_message = |input: bool, output: bool| {
            if input {
                format!(
                    "Input \"{name}\" is incorrectly declared as static member of \"{}\".",
                    c.class
                )
            } else {
                let what = if output { "Output" } else { "Query" };
                format!("{what} is incorrectly declared on a static class member.")
            }
        };
        let mut has_query = false;
        for a in m.annotations {
            let field_input = self.is_framework(lib, a, "Input");
            let field_output = !field_input && self.is_framework(lib, a, "Output");
            let alias = a.positional().first().and_then(ConstExpr::as_string);
            if field_input {
                if is_input {
                    let what = if base == "input" { "signal" } else { "model" };
                    let message = format!("Using @Input with a {what} input is not allowed.");
                    self.error(lib, a.offset, message);
                } else if let Err(e) = bind(&mut c.inputs, "Input", alias.unwrap_or(name), name) {
                    self.error(lib, m.offset, e);
                }
            } else if field_output {
                if is_output {
                    let what = if base == "model" {
                        "a model input"
                    } else {
                        "\"output()\""
                    };
                    let message = format!("Using @Output with {what} is not allowed.");
                    self.error(lib, a.offset, message);
                } else if let Err(e) = bind(&mut c.outputs, "Output", alias.unwrap_or(name), name) {
                    self.error(lib, m.offset, e);
                }
            } else if QUERY_ANNOTATIONS
                .iter()
                .any(|q| self.is_framework(lib, a, q))
            {
                if is_query {
                    let message = format!(
                        "Using @{} with a signal-based query is not allowed.",
                        a.name
                    );
                    self.error(lib, a.offset, message);
                } else if has_query {
                    self.error(lib, a.offset, "Cannot combine multiple query decorators.");
                } else if m
                    .annotations
                    .iter()
                    .any(|i| self.is_framework(lib, i, "Input"))
                {
                    self.error(
                        lib,
                        a.offset,
                        "Cannot combine @Input decorators with query decorators",
                    );
                }
                has_query = true;
            } else {
                continue;
            }
            if m.is_static {
                self.error(lib, m.offset, static_message(field_input, field_output));
            }
        }
        if !is_input && !is_output && !is_query {
            return;
        }
        if m.is_static {
            self.error(lib, m.offset, static_message(is_input, is_output));
            return;
        }
        if name.starts_with('_') {
            let message = format!(
                "Cannot use \"{base}\" on a class member that is declared as private. Update the class field to be public."
            );
            self.error(lib, m.offset, message);
        }
        let binding = m.alias.as_deref().unwrap_or(name);
        if is_input {
            if let Err(e) = bind(&mut c.inputs, "Input", binding, name) {
                self.error(lib, m.offset, e);
            }
            if c.meta_inputs.iter().any(|n| n == name) {
                let message = format!(
                    "Input \"{name}\" is also declared as non-signal in @{}.",
                    c.annotation
                );
                self.error(lib, m.offset, message);
            }
        }
        if is_output {
            let binding = if base == "model" {
                format!("{binding}Change")
            } else {
                binding.to_string()
            };
            if let Err(e) = bind(&mut c.outputs, "Output", &binding, name) {
                self.error(lib, m.offset, e);
            }
            if c.meta_outputs.iter().any(|n| n == name) {
                let message = format!(
                    "Output \"{name}\" is unexpectedly declared in @{} as well.",
                    c.annotation
                );
                self.error(lib, m.offset, message);
            }
        }
    }

    /// Reads `schemas`.
    fn schemas(&mut self, lib: &Arc<Library>, e: &ConstExpr) -> Schemas {
        let mut out = Schemas::default();
        let Some(elements) = e.as_list() else {
            self.error(lib, e.offset, "Component.schemas must be a list literal");
            return out;
        };
        for el in elements {
            let schema = match &el.kind {
                ExprKind::Identifier { prefix, name } => match name.as_str() {
                    "customElementsSchema" => Some((prefix, name, &mut out.custom_elements)),
                    "noErrorsSchema" => Some((prefix, name, &mut out.no_errors)),
                    _ => None,
                },
                _ => None,
            };
            if let Some((prefix, name, flag)) = schema {
                let r = self.program.resolve(lib, name, prefix.as_deref());
                let declaration = self.resolved(lib, r);
                if declaration.is_some_and(|d| is_framework_library(&d.library.uri)) {
                    *flag = true;
                    continue;
                }
            }
            let message = format!("'{}' is not a valid Component schema", source(lib, el));
            self.error(lib, el.offset, message);
        }
        out
    }

    fn exported(&mut self, lib: &Arc<Library>, e: &ConstExpr, class: &str, what: &str) -> String {
        let text = source(lib, e).to_string();
        self.check_exported(lib, &text, e.offset, class, what);
        text
    }

    fn check_exported(
        &mut self,
        lib: &Arc<Library>,
        text: &str,
        offset: usize,
        class: &str,
        what: &str,
    ) {
        self.check_exported_of(lib, lib, text, offset, class, what);
    }

    /// Reports in `lib` the private names in a piece of the source of `scope`.
    fn check_exported_of(
        &mut self,
        lib: &Arc<Library>,
        scope: &Arc<Library>,
        text: &str,
        offset: usize,
        class: &str,
        what: &str,
    ) {
        if !text.contains('_') {
            return;
        }
        let tokens = tokenize(text);
        let owner = scope.owner();
        for i in 0..tokens.eof_index {
            if tokens.kinds[i] != Tk::Identifier {
                continue;
            }
            let name = tokens.lexeme(i);
            if !name.starts_with('_') || name.bytes().all(|b| b == b'_') {
                continue;
            }
            let member = i > 0 && tokens.lexeme(i - 1) == ".";
            if !member && !self.program.declares(&owner, name) {
                continue;
            }
            self.error(
                lib,
                offset + tokens.starts[i] as usize,
                format!(
                    "'{name}' is private to its library and cannot be used in the {what} of {class}"
                ),
            );
        }
    }

    fn string_list(
        &mut self,
        lib: &Arc<Library>,
        e: Option<&ConstExpr>,
        what: &str,
    ) -> Vec<Literal> {
        let Some(e) = e else { return Vec::new() };
        let Some(elements) = e.as_list() else {
            self.error(lib, e.offset, format!("{what} must be a list literal"));
            return Vec::new();
        };
        let mut out = Vec::new();
        for el in elements {
            match el.as_plain_string() {
                Some(s) => out.push(Literal {
                    value: s.to_string(),
                    offset: el.offset,
                    end: el.end,
                }),
                None => self.error(
                    lib,
                    el.offset,
                    format!("{what} must be a list of string literals"),
                ),
            }
        }
        out
    }

    fn component(
        &mut self,
        lib: &Arc<Library>,
        c: &ClassInfo,
        a: &Annotation,
        compat: bool,
    ) -> ComponentMeta {
        let args = a.arguments.as_ref();
        let named = |name: &str| a.named(name);
        let mut template = None;
        if let Some(t) = named("template") {
            match t.as_plain_string() {
                Some(s) => {
                    template = Some(Literal {
                        value: s.to_string(),
                        offset: t.offset,
                        end: t.end,
                    })
                }
                None => self.error(
                    lib,
                    t.offset,
                    "template must be a string literal without interpolation",
                ),
            }
        }
        let template_url = named_string(args, "templateUrl");
        if template.is_none() && template_url.is_none() {
            self.error(lib, a.offset, "component is missing a template");
        }
        // A single string is accepted too, after the error of the list check.
        let styles = self.string_list(lib, named("styles"), "styles");
        let mut style_urls: Vec<String> = self
            .string_list(lib, named("styleUrls"), "styleUrls")
            .into_iter()
            .map(|l| l.value)
            .collect();
        style_urls.extend(named_string(args, "styleUrl"));
        let mut imports = Vec::new();
        let mut imports_offset = None;
        if let Some(e) = named("imports") {
            match e.as_list() {
                Some(l) => {
                    imports = l.to_vec();
                    imports_offset = Some(e.offset);
                }
                None => self.error(lib, e.offset, "'imports' must be a list literal"),
            }
        }
        let schemas = named("schemas").map_or_else(Schemas::default, |e| self.schemas(lib, e));
        let view_providers_source =
            named("viewProviders").map(|e| self.exported(lib, e, &c.name, "viewProviders"));
        let animations_source =
            named("animations").map(|e| self.exported(lib, e, &c.name, "animations"));
        let on_push = named("changeDetection").is_some_and(|e| source(lib, e).ends_with("onPush"));
        let encapsulation = named("encapsulation").map_or(Encapsulation::Emulated, |e| {
            let s = source(lib, e);
            if s.ends_with("experimentalIsolatedShadowDom") {
                Encapsulation::ExperimentalIsolatedShadowDom
            } else if s.ends_with("none") {
                Encapsulation::None
            } else if s.ends_with("shadowDom") {
                Encapsulation::ShadowDom
            } else {
                Encapsulation::Emulated
            }
        });
        let mut preserve_whitespaces = named("preserveWhitespaces")
            .and_then(ConstExpr::as_bool)
            .unwrap_or(false);
        let mut exports = Vec::new();
        if compat {
            imports.clear();
            for e in ["directives", "pipes"].into_iter().filter_map(named) {
                match e.as_list() {
                    Some(l) => imports.extend_from_slice(l),
                    None => imports.push(e.clone()),
                }
            }
            if let Some(e) = named("exports") {
                exports = self.template_exports(lib, e);
            }
            preserve_whitespaces = named("preserveWhitespace")
                .and_then(ConstExpr::as_bool)
                .unwrap_or(preserve_whitespaces);
        }
        ComponentMeta {
            template,
            template_url,
            styles,
            style_urls,
            imports,
            imports_offset,
            exports,
            view_providers_source,
            view_providers_expr: named("viewProviders").cloned(),
            animations_source,
            on_push,
            encapsulation,
            preserve_whitespaces,
            schemas,
        }
    }

    /// The names that `exports` makes visible: an import prefix stands for what
    /// is behind it.
    fn template_exports(&mut self, lib: &Arc<Library>, e: &ConstExpr) -> Vec<String> {
        let Some(elements) = e.as_list() else {
            self.error(lib, e.offset, "'exports' must be a list literal");
            return Vec::new();
        };
        let mut out = Vec::new();
        for el in elements {
            match &el.kind {
                ExprKind::Identifier { prefix, name } => {
                    out.push(prefix.as_ref().unwrap_or(name).clone());
                }
                ExprKind::PropertyAccess { target, .. }
                    if matches!(&target.kind, ExprKind::Identifier { .. }) =>
                {
                    if let ExprKind::Identifier { name, .. } = &target.kind {
                        out.push(name.clone());
                    }
                }
                _ => self.error(
                    lib,
                    el.offset,
                    "exports entries must be identifiers, optionally prefixed by an import prefix",
                ),
            }
        }
        out
    }

    fn directive(
        &mut self,
        lib: &Arc<Library>,
        c: &ClassInfo,
        a: &Annotation,
        m: &mut DirectiveMeta,
        is_component: bool,
    ) {
        let args = a.arguments.as_ref();
        let named = |name: &str| a.named(name);
        m.selector = named_string(args, "selector");
        if m.is_compat
            && let Some(s) = &m.selector
        {
            // `template` followed by `-` is another element name.
            let mut out = String::new();
            let mut last = 0;
            for x in TEMPLATE_SELECTOR.captures_iter(s) {
                let end = x.get(0).map_or(0, |g| g.end());
                out.push_str(&s[last..end]);
                if !s[end..].starts_with('-') {
                    out.truncate(out.len() - "template".len());
                    out.push_str("ng-template");
                }
                last = end;
            }
            out.push_str(&s[last..]);
            m.selector = Some(out);
        }
        if let Some(s) = m.selector.as_deref().filter(|s| !s.is_empty())
            && let Err(e) = CssSelector::parse(s)
        {
            let message = format!("Invalid selector \"{s}\" of {}: {e}", c.name);
            self.error(lib, a.offset, message);
            m.selector = None;
        }
        // Without a selector the directive applies only as a host directive, or
        // is a base class.
        if m.selector.as_deref() == Some("") && !is_component {
            self.error(
                lib,
                a.offset,
                format!("Directive {} has no selector, please add it!", c.name),
            );
        }
        if let Some(e) = named_string(args, "exportAs") {
            m.export_as = e.split(',').map(|s| trim(s).to_string()).collect();
        }
        if let Some(e) = named("providers") {
            m.providers_source = Some(self.exported(lib, e, &c.name, "providers"));
            m.providers_expr = Some(e.clone());
        }
        if m.is_compat {
            m.visibility_all = named("visibility").is_some_and(|e| source(lib, e).ends_with("all"));
        }
        for i in &c.interfaces {
            let base = trim(
                i.split('<')
                    .next()
                    .unwrap_or("")
                    .rsplit('.')
                    .next()
                    .unwrap_or(""),
            );
            match base {
                "OnInit" => m.lifecycle.on_init = true,
                "OnChanges" | "AfterChanges" | "AfterChangesHook" => m.lifecycle.on_changes = true,
                "DoCheck" => m.lifecycle.do_check = true,
                "AfterContentInit"
                | "AfterContentChecked"
                | "AfterViewInit"
                | "AfterViewChecked"
                | "OnDestroy" => m.lifecycle.post_order = true,
                _ => continue,
            }
            m.lifecycle.any = true;
        }
        m.lifecycle.any |= c.methods.iter().any(|x| x.name == "ngOnDestroy");
        if c.methods
            .iter()
            .any(|x| x.name == "ngControlCreate" && !x.is_static)
        {
            m.is_control_directive = true;
            m.has_control_update = c
                .methods
                .iter()
                .any(|x| x.name == "ngControlUpdate" && !x.is_static);
            for f in c
                .fields
                .iter()
                .filter(|f| f.name == "ngControlPassThroughInput" && f.is_static)
            {
                match f.initializer.as_ref().and_then(ConstExpr::as_plain_string) {
                    Some(s) if f.is_const => m.control_pass_through_input = Some(s.to_string()),
                    _ => self.error(
                        lib,
                        f.offset,
                        "ngControlPassThroughInput must be a static const String literal",
                    ),
                }
            }
        }
        self.template_guards(lib, c, m);
        let class = m.class.class.clone();
        let mut seen = vec![class.clone()];
        self.inherited_members(&class, m, &mut seen, is_component);
        self.annotation_members(lib, a, m);
        self.own_members(lib, c, m);
        if !m.is_compat {
            let kind = if is_component {
                "Component"
            } else {
                "Directive"
            };
            self.check_members(lib, c, a, kind);
        }
        m.class.deps = self.deps(lib, c, m.is_compat);
    }

    /// Reads the inputs, outputs, host bindings and host directives that the
    /// annotation of a class declares, the directive's own or a superclass's.
    fn annotation_members(&mut self, lib: &Arc<Library>, a: &Annotation, m: &mut DirectiveMeta) {
        let named = |name: &str| a.named(name);
        for s in self.string_list(lib, named("inputs"), "inputs") {
            let (class_property_name, binding_property_name) = split_binding(&s.value);
            m.inputs
                .retain(|i| i.class_property_name != class_property_name);
            m.inputs.push(InputMeta {
                class_property_name,
                binding_property_name,
                kind: InputKind::Field,
                required: false,
                ty: None,
                transform_source: None,
                transform_input_type: None,
                transform_unit: None,
            });
        }
        for s in self.string_list(lib, named("outputs"), "outputs") {
            let (class_property_name, binding_property_name) = split_binding(&s.value);
            m.outputs
                .retain(|o| o.class_property_name != class_property_name);
            m.outputs.push(OutputMeta {
                class_property_name,
                binding_property_name,
                kind: OutputKind::EmitterRef,
            });
        }
        if let Some(ConstExpr {
            kind: ExprKind::Map(entries),
            ..
        }) = named("host")
        {
            for (k, v) in entries {
                match (k.as_string(), v.as_string()) {
                    (Some(k), Some(v)) => m.host.add(k, v, !m.is_compat),
                    _ => self.error(lib, k.offset, "host bindings must be string literals"),
                }
            }
        }
        if let Some(e) = named("hostDirectives") {
            match e.as_list() {
                Some(elements) => {
                    for el in elements {
                        self.host_directive(lib, el, m);
                    }
                }
                None => self.error(lib, e.offset, "hostDirectives must be a list literal"),
            }
        }
    }

    fn host_directive(&mut self, lib: &Arc<Library>, e: &ConstExpr, m: &mut DirectiveMeta) {
        let mut config = HostDirectiveConfig {
            unit: Arc::clone(lib),
            offset: e.offset,
            directive: e.clone(),
            inputs: OrderedMap::default(),
            outputs: OrderedMap::default(),
        };
        let directive = match &e.kind {
            ExprKind::Identifier { .. } | ExprKind::PropertyAccess { .. } => Some(e),
            ExprKind::Instantiation(i)
                if i.type_name.rsplit('.').next() == Some("HostDirective") =>
            {
                for (name, names) in [
                    ("inputs", &mut config.inputs),
                    ("outputs", &mut config.outputs),
                ] {
                    for s in self.string_list(lib, i.arguments.get(name), name) {
                        let (public, exposed) = split_binding(&s.value);
                        names.set(&public, exposed);
                    }
                }
                i.arguments.positional.first()
            }
            _ => None,
        };
        match directive {
            Some(d) => {
                config.directive = d.clone();
                m.host_directives.push(config);
            }
            None => self.error(
                lib,
                e.offset,
                "Host directives must be directive classes or HostDirective(...) entries",
            ),
        }
    }

    fn template_guards(&mut self, lib: &Arc<Library>, c: &ClassInfo, m: &mut DirectiveMeta) {
        const PREFIX: &str = "ngTemplateGuard_";
        for mt in c.methods.iter().filter(|m| m.is_static) {
            if mt.name == "ngTemplateContextGuard" && mt.kind == MethodKind::Method {
                m.context_guard = Some(self.non_null_members(lib, mt.return_type.as_deref()));
            } else if let Some(input) = mt.name.strip_prefix(PREFIX).filter(|i| !i.is_empty()) {
                match mt.kind {
                    MethodKind::Method => {
                        set_template_guard(m, input, TemplateGuardKind::Invocation)
                    }
                    MethodKind::Getter => set_template_guard(m, input, TemplateGuardKind::Binding),
                    _ => {}
                }
            }
        }
        for f in c.fields.iter().filter(|f| f.is_static) {
            let Some(input) = f.name.strip_prefix(PREFIX).filter(|i| !i.is_empty()) else {
                continue;
            };
            if f.initializer.as_ref().and_then(ConstExpr::as_string) == Some("binding") {
                set_template_guard(m, input, TemplateGuardKind::Binding);
            }
        }
    }

    fn non_null_members(&mut self, lib: &Arc<Library>, ty: Option<&str>) -> Vec<String> {
        let Some(ty) = ty else { return Vec::new() };
        let mut name = trim(ty);
        name = name.strip_suffix('?').unwrap_or(name);
        name = name.split('<').next().unwrap_or("");
        let r = self.program.resolve_dotted(lib, name);
        let Some(class) = self.resolved(lib, r).and_then(|d| d.class) else {
            return Vec::new();
        };
        let marked = |t: &Option<String>| {
            t.as_deref()
                .is_some_and(|t| NON_NULL_MEMBER.is_match(trim(t)))
        };
        let info = class.info();
        let fields = info
            .fields
            .iter()
            .filter(|f| !f.is_static && marked(&f.ty))
            .map(|f| f.name.clone());
        let getters = info
            .methods
            .iter()
            .filter(|g| !g.is_static && g.kind == MethodKind::Getter && marked(&g.return_type))
            .map(|g| g.name.clone());
        fields.chain(getters).collect()
    }

    fn inherited_members(
        &mut self,
        class: &ClassRef,
        m: &mut DirectiveMeta,
        seen: &mut Vec<ClassRef>,
        is_component: bool,
    ) {
        let info = class.info();
        for t in info.superclass.iter().chain(&info.mixins) {
            let (prefix, name) = split_type_name(t);
            let Ok(Some(decl)) = self.program.resolve(&class.unit, name, prefix) else {
                continue;
            };
            let Some(parent) = decl.class else { continue };
            if seen.iter().any(|s| s.same(&parent)) {
                continue;
            }
            seen.push(parent.clone());
            self.inherited_members(&parent, m, seen, is_component);
            let annotations = &parent.info().annotations;
            let annotation = self
                .find(&parent.unit, annotations, "Directive")
                .or_else(|| self.find(&parent.unit, annotations, "Component"));
            if let Some(a) = annotation
                && !self.is_compat(&parent.unit, a)
            {
                self.annotation_members(&parent.unit, a, m);
                if self.find(&parent.unit, annotations, "Component").is_some() {
                    let parent_name = &parent.info().name;
                    if is_component {
                        if a.named("animations").is_some() {
                            m.animated_superclass = Some((decl.library, parent_name.clone()));
                        }
                    } else if !m.is_compat && m.selector.is_some() {
                        // Abstract directives may extend components.
                        let own = m.class.info();
                        let message = format!(
                            "Directives cannot inherit Components. Directive {} is attempting to extend component {parent_name}",
                            own.name
                        );
                        let (unit, offset) = (Arc::clone(m.class.unit()), own.name_offset);
                        self.error(&unit, offset, message);
                    }
                }
            }
            self.own_members(&parent.unit, parent.info(), m);
        }
    }

    fn own_members(&mut self, lib: &Arc<Library>, c: &ClassInfo, m: &mut DirectiveMeta) {
        let class_name = m.name().to_string();
        for f in c.fields.iter().filter(|f| !f.is_static) {
            let call = f.initializer_call();
            signal_member(
                m,
                &f.name,
                f.ty.as_deref(),
                call.as_ref().map(|(callee, ..)| callee.as_str()),
            );
            if let Some((callee, type_args, args)) = &call {
                let type_args = split_type_args(*type_args);
                let alias = || named_string(Some(args), "alias").unwrap_or_else(|| f.name.clone());
                match callee.as_str() {
                    "input"
                    | "input.required"
                    | "input.withTransform"
                    | "input.requiredWithTransform" => {
                        let transform_source = args
                            .get("transform")
                            .map(|t| self.exported(lib, t, &class_name, "input transform"));
                        m.inputs.push(InputMeta {
                            class_property_name: f.name.clone(),
                            binding_property_name: alias(),
                            kind: InputKind::Signal,
                            required: callee.contains("required"),
                            ty: type_args.first().cloned(),
                            transform_source,
                            transform_unit: None,
                            transform_input_type: type_args.get(1).cloned(),
                        });
                        continue;
                    }
                    "model" | "model.required" => {
                        let alias = alias();
                        m.outputs.push(OutputMeta {
                            class_property_name: f.name.clone(),
                            binding_property_name: format!("{alias}Change"),
                            kind: OutputKind::Model,
                        });
                        m.inputs.push(InputMeta {
                            class_property_name: f.name.clone(),
                            binding_property_name: alias,
                            kind: InputKind::Model,
                            required: callee == "model.required",
                            ty: type_args.first().cloned(),
                            transform_source: None,
                            transform_unit: None,
                            transform_input_type: None,
                        });
                        continue;
                    }
                    "output" | "outputFromStream" => {
                        let stream = callee == "outputFromStream";
                        m.outputs.push(OutputMeta {
                            class_property_name: f.name.clone(),
                            binding_property_name: if stream { f.name.clone() } else { alias() },
                            kind: if stream {
                                OutputKind::Stream
                            } else {
                                OutputKind::EmitterRef
                            },
                        });
                        continue;
                    }
                    "viewChild"
                    | "viewChild.required"
                    | "viewChildren"
                    | "contentChild"
                    | "contentChild.required"
                    | "contentChildren" => {
                        if let Some(q) = self.signal_query(lib, f, callee, args, &class_name) {
                            let list = if callee.starts_with("view") {
                                &mut m.view_queries
                            } else {
                                &mut m.content_queries
                            };
                            list.push(q);
                        }
                        continue;
                    }
                    _ => {}
                }
            }
            // `final changes = EventEmitter<int>()`: the type of the initializer.
            let inferred = call.map(|(callee, type_args, _)| {
                let name = callee.split('.').next().unwrap_or("");
                format!("{name}{}", type_args.unwrap_or(""))
            });
            self.member_annotations(
                lib,
                m,
                &f.annotations,
                &f.name,
                f.ty.as_deref(),
                false,
                None,
                inferred.as_deref(),
            );
        }
        m.instance_methods
            .retain(|x| !c.fields.iter().any(|f| !f.is_static && f.name == x.name));
        let same_library = lib.owner().uri == m.class.library.uri;
        for method in c.methods.iter().filter(|m| !m.is_static) {
            if matches!(method.kind, MethodKind::Method | MethodKind::Getter) {
                m.instance_methods.retain(|x| x.name != method.name);
            }
            if method.kind == MethodKind::Method {
                let event = method.parameters.iter().find(|p| !p.is_named);
                m.instance_methods.push(InstanceMethod {
                    name: method.name.clone(),
                    takes_event: event.is_some(),
                    event_type: event
                        .filter(|_| same_library && method.type_parameters.is_none())
                        .and_then(|p| p.ty.clone()),
                });
            }
            if method.kind == MethodKind::Getter {
                signal_member(m, &method.name, method.return_type.as_deref(), None);
            }
            let is_setter = method.kind == MethodKind::Setter;
            let ty = if is_setter && !method.parameters.is_empty() {
                method.parameters[0].ty.as_deref()
            } else {
                method.return_type.as_deref()
            };
            self.member_annotations(
                lib,
                m,
                &method.annotations,
                &method.name,
                ty,
                is_setter,
                Some(&method.parameters),
                None,
            );
        }
    }

    fn signal_query(
        &mut self,
        lib: &Arc<Library>,
        f: &Variable,
        callee: &str,
        args: &Arguments,
        class: &str,
    ) -> Option<QueryMeta> {
        let Some(pred) = args.positional.first() else {
            self.error(lib, f.offset, format!("{callee} requires a locator"));
            return None;
        };
        let predicate = match pred.as_string() {
            Some(s) => Predicate::References(vec![s.to_string()]),
            None => Predicate::Type(self.exported(lib, pred, class, "query locator")),
        };
        let children = callee.ends_with("Children");
        let read = args
            .get("read")
            .map(|r| self.exported(lib, r, class, "query read token"));
        Some(QueryMeta {
            unit: Arc::clone(lib),
            property_name: f.name.clone(),
            predicate,
            first: !children,
            descendants: args
                .get("descendants")
                .and_then(ConstExpr::as_bool)
                .unwrap_or(callee.starts_with("view") || !children),
            is_signal: true,
            read,
            is_static: false,
            emit_distinct_changes_only: true,
            member_type: None,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn member_annotations(
        &mut self,
        lib: &Arc<Library>,
        m: &mut DirectiveMeta,
        annotations: &[Annotation],
        name: &str,
        ty: Option<&str>,
        is_setter: bool,
        parameters: Option<&[Parameter]>,
        initializer_type: Option<&str>,
    ) {
        let class_name = m.name().to_string();
        for a in annotations {
            let pos = a.positional();
            let first_string = pos.first().and_then(ConstExpr::as_string);
            match a.name.as_str() {
                "Input" if self.is_framework(lib, a, "Input") => {
                    let transform_source = pos
                        .get(2)
                        .map(|t| self.exported(lib, t, &class_name, "input transform"));
                    m.inputs.retain(|i| i.class_property_name != name);
                    m.inputs.push(InputMeta {
                        class_property_name: name.to_string(),
                        binding_property_name: first_string.unwrap_or(name).to_string(),
                        kind: if is_setter {
                            InputKind::Setter
                        } else {
                            InputKind::Field
                        },
                        required: pos.get(1).and_then(ConstExpr::as_bool).unwrap_or(false),
                        ty: ty.map(str::to_string),
                        transform_source,
                        transform_unit: Some(Arc::clone(lib)),
                        transform_input_type: None,
                    });
                }
                "Output" if self.is_framework(lib, a, "Output") => {
                    let stream = ty
                        .or(initializer_type)
                        .is_some_and(|t| t.starts_with("Stream") || t.starts_with("EventEmitter"));
                    m.outputs.retain(|o| o.class_property_name != name);
                    m.outputs.push(OutputMeta {
                        class_property_name: name.to_string(),
                        binding_property_name: first_string.unwrap_or(name).to_string(),
                        kind: if stream {
                            OutputKind::Stream
                        } else {
                            OutputKind::EmitterRef
                        },
                    });
                }
                "HostBinding" if self.is_framework(lib, a, "HostBinding") => {
                    m.host
                        .properties
                        .set(first_string.unwrap_or(name), name.to_string());
                }
                "HostListener" if self.is_framework(lib, a, "HostListener") => {
                    let Some(event) = first_string else {
                        self.error(lib, a.offset, "@HostListener requires an event name");
                        continue;
                    };
                    let mut args: Vec<String> = if pos.len() > 1 {
                        self.string_list(lib, pos.get(1), "@HostListener args")
                            .into_iter()
                            .map(|l| l.value)
                            .collect()
                    } else {
                        Vec::new()
                    };
                    if m.is_compat
                        && pos.len() == 1
                        && parameters.is_some_and(|p| p.iter().filter(|p| !p.is_named).count() == 1)
                    {
                        args = vec!["$event".to_string()];
                    }
                    m.host
                        .listeners
                        .set(event, format!("{name}({})", args.join(", ")));
                }
                q @ ("ViewChild" | "ViewChildren" | "ContentChild" | "ContentChildren") => {
                    let Some(pred) = pos.first().filter(|_| self.is_framework(lib, a, q)) else {
                        continue;
                    };
                    let predicate = match pred.as_string() {
                        Some(s) => Predicate::References(
                            s.split(',').map(|s| trim(s).to_string()).collect(),
                        ),
                        None => {
                            Predicate::Type(self.exported(lib, pred, &class_name, "query locator"))
                        }
                    };
                    let read = a
                        .named("read")
                        .map(|r| self.exported(lib, r, &class_name, "query read token"));
                    let flag = |n: &str| a.named(n).and_then(ConstExpr::as_bool);
                    let query = QueryMeta {
                        unit: Arc::clone(lib),
                        property_name: name.to_string(),
                        predicate,
                        first: !q.ends_with("Children"),
                        descendants: flag("descendants")
                            .unwrap_or(m.is_compat || q != "ContentChildren"),
                        is_signal: false,
                        read,
                        is_static: flag("static").unwrap_or(false),
                        emit_distinct_changes_only: flag("emitDistinctChangesOnly").unwrap_or(true),
                        member_type: ty.map(str::to_string),
                    };
                    m.view_queries.retain(|x| x.property_name != name);
                    m.content_queries.retain(|x| x.property_name != name);
                    let list = if q.starts_with("View") {
                        &mut m.view_queries
                    } else {
                        &mut m.content_queries
                    };
                    list.push(query);
                }
                _ => {}
            }
        }
    }

    fn pipe(
        &mut self,
        lib: &Arc<Library>,
        c: &ClassInfo,
        index: usize,
        a: &Annotation,
    ) -> PipeMeta {
        let name = a
            .positional()
            .first()
            .and_then(ConstExpr::as_string)
            .map(str::to_string)
            .or_else(|| named_string(a.arguments.as_ref(), "name"));
        if name.is_none() {
            self.error(lib, a.offset, format!("Pipe {} is missing a name", c.name));
        }
        if !c.methods.iter().any(|m| m.name == "transform") {
            self.error(
                lib,
                c.offset,
                format!("Pipe {} must declare a transform() method", c.name),
            );
        }
        let mut class = ClassMeta::new(lib, index);
        class.deps = self.deps(lib, c, false);
        PipeMeta {
            class,
            pipe_name: name.unwrap_or_else(|| c.name.clone()),
            pure: a.named("pure").and_then(ConstExpr::as_bool).unwrap_or(true),
        }
    }

    fn deps(
        &mut self,
        lib: &Arc<Library>,
        c: &ClassInfo,
        compat: bool,
    ) -> Option<Vec<DependencyMeta>> {
        if c.constructors.is_empty() {
            return Some(Vec::new());
        }
        let ctor = c
            .constructors
            .iter()
            .rfind(|k| k.name.is_none() && !k.is_factory)
            .or_else(|| c.constructors.iter().find(|k| k.name.is_none()));
        let Some(ctor) = ctor else {
            self.error(
                lib,
                c.offset,
                format!(
                    "{} needs an unnamed constructor to be created by dependency injection",
                    c.name
                ),
            );
            return None;
        };
        self.parameter_deps(lib, &c.name, &ctor.parameters, Some(c), compat, false)
    }

    fn super_parameter_type(
        &self,
        lib: &Arc<Library>,
        c: &ClassInfo,
        p: &Parameter,
        index: usize,
        seen: &mut Vec<ClassRef>,
    ) -> Option<(String, Arc<Library>)> {
        let (prefix, name) = split_type_name(c.superclass.as_deref()?);
        let class = self
            .program
            .resolve(lib, name, prefix)
            .ok()
            .flatten()?
            .class?;
        if seen.iter().any(|s| s.same(&class)) {
            return None;
        }
        seen.push(class.clone());
        let sc = class.info();
        let ctor = sc.constructors.iter().find(|k| k.name.is_none())?;
        let target = if p.is_named {
            ctor.parameters
                .iter()
                .find(|q| q.is_named && q.name == p.name)?
        } else {
            ctor.parameters.iter().filter(|q| !q.is_named).nth(index)?
        };
        if let Some(ty) = &target.ty {
            return Some((ty.clone(), class.unit));
        }
        if target.is_initializing_formal
            && let Some(f) = sc.fields.iter().find(|f| f.name == target.name)
        {
            return Some((f.ty.clone()?, class.unit));
        }
        if target.is_super_formal {
            let index = super_index(&ctor.parameters, target);
            return self.super_parameter_type(&class.unit, sc, target, index, seen);
        }
        None
    }

    fn is_token_constant(&self, lib: &Arc<Library>, a: &Annotation) -> bool {
        let Ok(Some(decl)) = self.program.resolve(lib, &a.name, a.prefix.as_deref()) else {
            return false;
        };
        if decl.kind != DeclarationKind::Variable {
            return false;
        }
        let Some(v) = decl
            .library
            .info
            .variables
            .iter()
            .find(|v| v.name == a.name && v.is_const)
        else {
            return false;
        };
        let callee = match v.initializer_call() {
            Some((callee, _, _)) => callee,
            None => match &v.ty {
                Some(t) => trim(t.split('<').next().unwrap_or("")).to_string(),
                None => return false,
            },
        };
        let (prefix, name) = match callee.split_once('.') {
            Some((p, rest)) if !p.starts_with(|c: char| c.is_uppercase()) => {
                (Some(p), rest.split('.').next().unwrap_or(""))
            }
            Some((n, _)) => (None, n),
            None => (None, callee.as_str()),
        };
        (name == "OpaqueToken" || name == "MultiToken")
            && matches!(self.program.resolve(&decl.library, name, prefix), Ok(Some(d)) if is_compat_library(&d.library.uri))
    }

    /// Whether `ty` is the `Injector` of the AngularDart dialect.
    fn is_compat_injector(&self, lib: &Arc<Library>, ty: Option<&str>) -> bool {
        let Some(ty) = ty else { return false };
        let (prefix, name) = split_type_name(ty);
        name == "Injector"
            && matches!(self.program.resolve(lib, name, prefix), Ok(Some(d))
                if is_compat_library(&d.library.uri) && d.library.uri.ends_with("/compat/core/di.dart"))
    }

    fn parameter_deps(
        &mut self,
        lib: &Arc<Library>,
        owner: &str,
        parameters: &[Parameter],
        c: Option<&ClassInfo>,
        compat: bool,
        service: bool,
    ) -> Option<Vec<DependencyMeta>> {
        const WHAT: &str = "constructor dependencies";
        let mut deps = Vec::new();
        let mut skip_positional = false;
        for p in parameters {
            let mut token = p.ty.clone();
            let mut unit = lib.clone();
            let mut inject_token = false;
            let mut optional = p.ty.as_deref().is_some_and(|t| t.ends_with('?'));
            let (mut is_self, mut skip_self, mut host, mut optional_annotation) =
                (false, false, false, false);
            let mut attr = None;
            for a in &p.annotations {
                if self.is_framework(lib, a, "Inject") {
                    if let Some(e) = a.positional().first() {
                        token = Some(self.exported(lib, e, owner, WHAT));
                        inject_token = true;
                    }
                } else if self.is_framework(lib, a, "Optional") {
                    optional = true;
                    optional_annotation = true;
                } else if self.is_framework(lib, a, "Self") {
                    is_self = true;
                } else if self.is_framework(lib, a, "SkipSelf") {
                    skip_self = true;
                } else if self.is_framework(lib, a, "Host") {
                    host = true;
                } else if self.is_framework(lib, a, "Attribute") {
                    if let Some(s) = a.positional().first().and_then(ConstExpr::as_string) {
                        attr = Some(s.to_string());
                    }
                } else if compat
                    && a.arguments.is_none()
                    && a.constructor_name.is_none()
                    && self.is_token_constant(lib, a)
                {
                    let t = match &a.prefix {
                        Some(p) => format!("{p}.{}", a.name),
                        None => a.name.clone(),
                    };
                    self.check_exported(lib, &t, a.offset, owner, WHAT);
                    token = Some(t);
                    inject_token = true;
                }
            }
            if compat && attr.is_none() {
                if p.is_named && !p.is_required {
                    continue;
                }
                if p.is_optional_positional
                    && (skip_positional || (!optional_annotation && !inject_token))
                {
                    skip_positional = true;
                    continue;
                }
            }
            if token.is_none()
                && p.is_initializing_formal
                && let Some(c) = c
            {
                for f in c.fields.iter().filter(|f| f.name == p.name) {
                    token.clone_from(&f.ty);
                }
            }
            if token.is_none()
                && p.is_super_formal
                && let Some(c) = c
            {
                let index = super_index(parameters, p);
                let found = self.super_parameter_type(lib, c, p, index, &mut Vec::new());
                if let Some((ty, library)) = found {
                    (token, unit) = (Some(ty), library);
                }
            }
            if let Some(t) = &token
                && !inject_token
                && attr.is_none()
            {
                self.check_exported_of(lib, &unit, &t.clone(), p.offset, owner, WHAT);
            }
            if token.is_none() && attr.is_none() {
                if p.default_value.is_some() || (p.is_named && !p.is_required) {
                    continue;
                }
                self.error(
                    lib,
                    p.offset,
                    format!(
                        "No suitable injection token for parameter '{}' of '{owner}'.",
                        p.name
                    ),
                );
                return None;
            }
            let declared = if inject_token {
                token.as_deref()
            } else {
                p.ty.as_deref().or(token.as_deref())
            };
            let declared = declared.filter(|_| attr.is_none());
            let compat_kind = if self.is_compat_injector(&unit, declared) {
                Some(CompatDependencyKind::Injector)
            } else if let Some(ty) = declared.filter(|_| compat && !inject_token) {
                let (prefix, name) = split_type_name(ty);
                if is_host_element_type(self.program, &unit, ty) {
                    Some(CompatDependencyKind::HostElement)
                } else if !service && name == "ComponentLoader" {
                    let r = self.program.resolve(&unit, name, prefix);
                    self.resolved(lib, r)
                        .filter(|d| is_compat_library(&d.library.uri))
                        .map(|_| CompatDependencyKind::ComponentLoader)
                } else {
                    None
                }
            } else {
                None
            };
            if let Some(t) = &mut token {
                if t.ends_with('?') {
                    t.pop();
                }
                if let Some(lt) = t.find('<').filter(|i| *i > 0)
                    && !t.starts_with("InjectionToken")
                {
                    t.truncate(lt);
                }
            }
            deps.push(DependencyMeta {
                token: token.unwrap_or_else(|| "String".to_string()),
                unit: (!Arc::ptr_eq(&unit, lib)).then_some(unit),
                name: p.name.clone(),
                is_named: p.is_named,
                optional,
                is_self,
                skip_self,
                host,
                token_value: compat && inject_token && attr.is_none(),
                attribute_name: attr,
                compat_kind,
            });
        }
        Some(deps)
    }
}

fn super_index(parameters: &[Parameter], p: &Parameter) -> usize {
    parameters
        .iter()
        .filter(|q| q.is_super_formal && !q.is_named)
        .position(|q| q.offset == p.offset)
        .unwrap_or(usize::MAX)
}
