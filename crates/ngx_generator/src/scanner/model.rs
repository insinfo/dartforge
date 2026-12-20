//! What the scanner reports about a Dart library.

/// A problem found while scanning.
#[derive(Clone, Debug)]
pub struct ScanError {
    pub message: String,
    pub offset: usize,
    pub end: usize,
}

/// The directives and declarations of one Dart file.
#[derive(Debug, Default)]
pub struct LibraryInfo {
    pub directives: Vec<Directive>,
    pub classes: Vec<ClassInfo>,
    pub variables: Vec<Variable>,
    pub functions: Vec<Method>,
    pub typedefs: Vec<TypedefInfo>,
    pub errors: Vec<ScanError>,
    /// The bodies of the functions, methods and constructors, in source order.
    pub bodies: Vec<(usize, usize)>,
}

/// The kind of a [`Directive`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DirectiveKind {
    Import,
    Export,
    Part,
    PartOf,
    Library,
}

/// An `import`, `export`, `part`, `part of` or `library` directive.
#[derive(Debug)]
pub struct Directive {
    pub kind: DirectiveKind,
    pub uri: String,
    pub prefix: Option<String>,
    pub deferred: bool,
    pub show: Vec<String>,
    pub hide: Vec<String>,
    /// The URIs of the `if (...)` clauses.
    pub configurations: Vec<String>,
    pub annotations: Vec<Annotation>,
    pub offset: usize,
    pub end: usize,
}

impl Directive {
    /// Whether the `show` and `hide` combinators let `name` through.
    pub fn allows(&self, name: &str) -> bool {
        (self.show.is_empty() || self.show.iter().any(|s| s == name))
            && !self.hide.iter().any(|h| h == name)
    }
}

/// The kind of a class-like declaration.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClassKind {
    Class,
    MixinApplication,
    Mixin,
    Enum,
    Extension,
    ExtensionType,
}

/// A class, mixin, enum, extension or extension type.
#[derive(Debug)]
pub struct ClassInfo {
    pub kind: ClassKind,
    pub name: String,
    pub modifiers: Vec<String>,
    pub type_parameters: Option<String>,
    pub superclass: Option<String>,
    pub interfaces: Vec<String>,
    pub mixins: Vec<String>,
    /// The types of the `on` clause.
    pub on_types: Vec<String>,
    pub annotations: Vec<Annotation>,
    pub constructors: Vec<Constructor>,
    /// The names of the values of an enum.
    pub enum_values: Vec<String>,
    pub fields: Vec<Variable>,
    pub methods: Vec<Method>,
    pub offset: usize,
    pub end: usize,
    pub name_offset: usize,
}

/// A metadata annotation.
#[derive(Clone, Debug)]
pub struct Annotation {
    pub name: String,
    pub prefix: Option<String>,
    pub constructor_name: Option<String>,
    pub arguments: Option<Arguments>,
    pub offset: usize,
    pub end: usize,
}

impl Annotation {
    /// The positional arguments, empty when there is no argument list.
    pub fn positional(&self) -> &[ConstExpr] {
        self.arguments.as_ref().map_or(&[], |a| &a.positional)
    }

    /// The named argument `name`.
    pub fn named(&self, name: &str) -> Option<&ConstExpr> {
        self.arguments.as_ref().and_then(|a| a.get(name))
    }
}

/// An argument list.
#[derive(Clone, Debug, Default)]
pub struct Arguments {
    pub positional: Vec<ConstExpr>,
    pub named: Vec<(String, ConstExpr)>,
}

impl Arguments {
    /// The named argument `name`.
    pub fn get(&self, name: &str) -> Option<&ConstExpr> {
        self.named.iter().find(|(n, _)| n == name).map(|(_, e)| e)
    }
}

/// A field or a top-level variable.
#[derive(Debug)]
pub struct Variable {
    pub name: String,
    pub ty: Option<String>,
    pub annotations: Vec<Annotation>,
    pub is_static: bool,
    pub is_final: bool,
    pub is_const: bool,
    pub is_late: bool,
    /// The initializer, when the scanner understands the whole expression.
    pub initializer: Option<ConstExpr>,
    /// Where the text of the initializer is.
    pub initializer_range: Option<(usize, usize)>,
    pub offset: usize,
    pub end: usize,
    pub name_offset: usize,
}

impl Variable {
    /// The callee, type arguments and arguments of an initializer that is a call.
    pub fn initializer_call(&self) -> Option<(String, Option<&str>, &Arguments)> {
        match &self.initializer {
            Some(ConstExpr {
                kind: ExprKind::Instantiation(i),
                ..
            }) => Some((i.callee(), i.type_arguments.as_deref(), &i.arguments)),
            _ => None,
        }
    }
}

/// A parameter of a constructor, method or function.
#[derive(Clone, Debug)]
pub struct Parameter {
    pub name: String,
    pub ty: Option<String>,
    pub is_named: bool,
    pub is_optional_positional: bool,
    pub is_required: bool,
    pub is_initializing_formal: bool,
    pub is_super_formal: bool,
    pub default_value: Option<String>,
    pub annotations: Vec<Annotation>,
    pub offset: usize,
    pub end: usize,
}

/// A constructor.
#[derive(Debug)]
pub struct Constructor {
    pub name: Option<String>,
    pub is_factory: bool,
    pub is_external: bool,
    /// Whether another constructor creates the object.
    pub redirects: bool,
    /// Where the initializer list, after the colon, is.
    pub initializers: Option<(usize, usize)>,
    pub parameters: Vec<Parameter>,
    pub offset: usize,
    pub end: usize,
}

/// The kind of a [`Method`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MethodKind {
    Method,
    Getter,
    Setter,
    Operator,
}

/// A method, accessor, operator or top-level function.
#[derive(Debug)]
pub struct Method {
    pub name: String,
    pub kind: MethodKind,
    pub is_static: bool,
    pub return_type: Option<String>,
    pub type_parameters: Option<String>,
    pub parameters: Vec<Parameter>,
    pub annotations: Vec<Annotation>,
    pub offset: usize,
    pub end: usize,
}

/// A `typedef`.
#[derive(Debug)]
pub struct TypedefInfo {
    pub name: String,
    pub offset: usize,
    pub end: usize,
}

/// A constant expression and its place in the source.
#[derive(Clone, Debug)]
pub struct ConstExpr {
    pub kind: ExprKind,
    pub offset: usize,
    pub end: usize,
}

/// A piece of a string literal with interpolations: text, or the source of an
/// expression.
#[derive(Clone, Debug)]
pub struct StringPart {
    pub value: String,
    pub is_expression: bool,
}

/// The shape of a [`ConstExpr`].
#[derive(Clone, Debug)]
pub enum ExprKind {
    Str {
        value: String,
        interpolated: bool,
        /// The pieces of an interpolated literal.
        parts: Vec<StringPart>,
    },
    Int,
    Double,
    Bool(bool),
    Null,
    Spread(Box<ConstExpr>),
    /// The elements and the source of the type argument, with its brackets.
    List(Vec<ConstExpr>, Option<String>),
    Set,
    Map(Vec<(ConstExpr, ConstExpr)>),
    Identifier {
        prefix: Option<String>,
        name: String,
    },
    PropertyAccess {
        target: Box<ConstExpr>,
        name: String,
    },
    Instantiation(Box<Instantiation>),
    FunctionReference,
    Raw,
}

/// A constructor or function call.
#[derive(Clone, Debug)]
pub struct Instantiation {
    pub type_name: String,
    pub prefix: Option<String>,
    pub constructor_name: Option<String>,
    pub type_arguments: Option<String>,
    pub arguments: Arguments,
}

impl Instantiation {
    /// The dotted name of what is called.
    pub fn callee(&self) -> String {
        let mut s = String::new();
        if let Some(p) = &self.prefix {
            s.push_str(p);
            s.push('.');
        }
        s.push_str(&self.type_name);
        if let Some(c) = &self.constructor_name {
            s.push('.');
            s.push_str(c);
        }
        s
    }
}

impl ClassInfo {
    /// Whether the class adds to another declaration.
    pub fn is_augment(&self) -> bool {
        self.modifiers.iter().any(|m| m == "augment")
    }

    /// Whether the class has the `abstract` modifier.
    pub fn is_abstract(&self) -> bool {
        self.modifiers.iter().any(|m| m == "abstract")
    }
}

impl ConstExpr {
    /// The value of a string literal, interpolated or not.
    pub fn as_string(&self) -> Option<&str> {
        match &self.kind {
            ExprKind::Str { value, .. } => Some(value),
            _ => None,
        }
    }

    /// The value of a string literal without interpolation.
    pub fn as_plain_string(&self) -> Option<&str> {
        match &self.kind {
            ExprKind::Str {
                value,
                interpolated: false,
                ..
            } => Some(value),
            _ => None,
        }
    }

    /// The value of a boolean literal.
    pub fn as_bool(&self) -> Option<bool> {
        match self.kind {
            ExprKind::Bool(b) => Some(b),
            _ => None,
        }
    }

    /// The elements of a list literal.
    pub fn as_list(&self) -> Option<&[ConstExpr]> {
        match &self.kind {
            ExprKind::List(l, _) => Some(l),
            _ => None,
        }
    }
}
