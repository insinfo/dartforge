//! Resolution of identifier and expression nodes in bodies to their declarations and semantic targets.
//!
//! Every semantic reference in the bodies of functions or initializers is recorded
//! in the side table [`UnitBodyTypes`], compactly indexed by [`ast::ExprId`].

use crate::table::{Type, TypeId, TypeParamId, TypeTable};
use dartforge_elements::model::{
    ClassId, Element, ExtensionId, FunctionElementId, LibraryId, VariableId,
};
use dartforge_frontend::ast;
use dartforge_intern::SymbolId;

/// Identifier of a local variable declared in a block or expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LocalId(pub u32);

/// Origin of a statically selected extension instantiation.
#[derive(Debug, Clone, Copy)]
pub enum ExtensionSite {
    Expression(ast::ExprId),
    Compound(ast::ExprId),
    Pattern(ast::PatternId),
    /// The `call` of the value of this index among the
    /// [`UnitBodyTypes::called_values`] of a call.
    Called(ast::ExprId, usize),
    Lexical,
}

/// The promoted types of the variables and of the properties from outside a function
/// where its code starts, in no particular order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EntryPromotions {
    pub locals: Vec<(SymbolId, TypeId)>,
    /// By the name of the property, whatever its receiver.
    pub properties: Vec<(SymbolId, TypeId)>,
}

/// Reference to a class or extension member (function/method or field/variable).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MemberRef {
    Function(FunctionElementId),
    Variable(VariableId),
}

/// Resolved target of a reference or identifier inside a body.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Resolved {
    /// Local variable declared in block scope (`var x`, `int x`, `for (var x...)`).
    Local(LocalId),
    /// Formal parameter of the enclosing function, method or closure.
    Parameter { index: u32, name: SymbolId },
    /// Generic type parameter, local or of the enclosing class/extension.
    TypeParameter(TypeParamId),
    /// Top-level element (class, top-level function, top-level variable, typedef, extension).
    Element(Element),
    /// Class member (field, getter, setter, method) accessed through an explicit or implicit (`this`) receiver.
    Member {
        class: ClassId,
        member: MemberRef,
        via_super: bool,
    },
    /// Import prefix (`import '...' as p; p.x`).
    Prefix(LibraryId),
    /// Member access on a receiver whose static type is `dynamic`.
    Dynamic,
    /// Extension member resolved for a call to a static extension method/getter/setter.
    ExtensionMember {
        extension: ExtensionId,
        member: FunctionElementId,
    },
    /// Class constructor called in an instantiation (`new C()`, `C.named()`).
    Constructor(FunctionElementId),
    /// The tear-off `E.new` or `E.named` of a constructor that the mixin
    /// application `class E = A with M;` forwards from a superclass. It creates
    /// an `E`, which the element alone does not say: it is the superclass's.
    ForwardedConstructor {
        application: ClassId,
        constructor: FunctionElementId,
    },
}

impl Resolved {
    pub fn is_extension_member(&self, program: &dartforge_elements::model::Program) -> bool {
        match self {
            Self::ExtensionMember { .. } => true,
            Self::Member { class, .. } => {
                program.class(*class).kind == dartforge_elements::model::ClassKind::ExtensionType
            }
            _ => false,
        }
    }
}

/// What a call `value(…)` goes through ([`UnitBodyTypes::called_values`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalledValues {
    /// First `value`, then what the `call` of each one gives, until one that is called
    /// as it is or whose `call` is a method.
    pub values: Box<[CalledValue]>,
    /// The first value that is read after the arguments: what the last getter or field
    /// of a class gives. `0` when that is `value` itself (`o.f(…)`).
    pub after_arguments: Option<usize>,
}

/// One of the values that a call `value(…)` goes through ([`CalledValues`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalledValue {
    /// The static type of the value, with the extension types.
    pub ty: TypeId,
    /// The `call` of the value: a member of a class, of an extension type or of an
    /// extension. `None` when the value is called as it is: a function, or one of type
    /// `Function`, `dynamic` or `Never`.
    pub call: Option<Resolved>,
    /// The type arguments of the extension that has the `call`.
    pub extension_arguments: Box<[TypeId]>,
}

impl CalledValue {
    /// The `call` is a method, which the call runs. Any other is read, and what it
    /// gives is called.
    pub fn is_method(&self, program: &dartforge_elements::model::Program) -> bool {
        match &self.call {
            Some(
                Resolved::Member {
                    member: MemberRef::Function(f),
                    ..
                }
                | Resolved::ExtensionMember { member: f, .. },
            ) => program.function(*f).kind == dartforge_elements::model::FunctionKind::Function,
            _ => false,
        }
    }

    /// The `call` is a getter or a field of a class.
    pub fn is_class_getter(&self, program: &dartforge_elements::model::Program) -> bool {
        matches!(&self.call, Some(call @ Resolved::Member { .. }) if !call.is_extension_member(program))
            && !self.is_method(program)
    }
}

/// The conversion of a value to the function that the place written expects
/// ([`UnitBodyTypes::written_functions`]): the tear-off of its `call`, the
/// instantiation of a generic function, or both, in this order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenFunction {
    /// The type of the value.
    pub from: TypeId,
    /// The type of the function written.
    pub to: TypeId,
    /// The value is an object, and the function is its `call`.
    pub call: bool,
    /// The type arguments of the instantiation; empty when there is none.
    pub type_args: Box<[TypeId]>,
}

/// A read whose value may not have the type that it is promoted to
/// ([`UnitBodyTypes::checked_reads`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckedRead {
    /// The type of the variable or of the property, without the promotion.
    pub declared: TypeId,
    /// What the value has to be: the bound alone of a `T & B`.
    pub promoted: TypeId,
}

/// What a compound assignment converts its index to, for each of the two
/// operators that take it ([`UnitBodyTypes::index_functions`]). `None` leaves
/// the value as it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexFunctions {
    /// For `[]`.
    pub read: Option<WrittenFunction>,
    /// For `[]=`.
    pub write: Option<WrittenFunction>,
}

/// Side tables of static types and resolutions for a single compilation unit.
///
/// Keeps vectors indexed directly by [`ast::ExprId::0 as usize`], without hashing
/// costs or heap pointers.
#[derive(Debug, Clone, Default)]
pub struct UnitBodyTypes {
    /// Inferred static type of each expression in the `ast.exprs` arena
    /// (empty while [`Self::lazy`] holds the size).
    static_types: Vec<TypeId>,
    /// Resolved target of identifier, property or call expressions.
    resolved: Vec<Option<Resolved>>,
    /// The expression count and the fallback type of tables that nobody wrote
    /// yet: the two vectors are only allocated on the first write. A pass of
    /// inference creates tables for every unit that may be inferred, and most
    /// of them are never touched (one pass per library would otherwise be
    /// quadratic in the number of libraries).
    lazy: Option<(u32, TypeId)>,
    /// Declared type (or inferred from the initializer) of each local variable,
    /// by the offset of the name in the declaration. The native backend stores
    /// the local in that type's representation (`int?` is a box, `int` is an
    /// `i64`), which cannot be deduced from the reads: they have the type
    /// promoted by flow analysis.
    pub local_types: std::collections::HashMap<usize, TypeId>,
    /// Declaration (name offset) of the local that each expression resolved to
    /// [`Resolved::Local`] reads or writes. Only filled in when
    /// [`crate::BodyInferrer::record_locals`] is on (the LSP, for renaming
    /// and finding references); the compiler does not pay for it.
    pub local_declarations: std::collections::HashMap<ast::ExprId, usize>,
    /// Local binding of metadata, by annotation start offset. Recorded during
    /// lexical inference when local declaration recording is enabled; constant
    /// evaluation must not fall back to a shadowed library declaration.
    pub metadata_local_declarations: std::collections::HashMap<usize, usize>,
    /// The static constant of its own class or extension that the annotation of a
    /// member names, by annotation start offset.
    pub metadata_member_constants: std::collections::HashMap<usize, VariableId>,
    /// Expressions whose type is the analyzer's recovery type (`InvalidType`, a
    /// read that does not resolve): in `static_types` they are `dynamic`, which
    /// is how `InvalidType` behaves; the mark only matters for display.
    pub invalid_types: std::collections::HashSet<ast::ExprId>,
    /// The runtime type (the CFE rule, which gives `runtimeType`) of a literal
    /// or local generator function (`sync*`/`async*`) without a written return
    /// type, when it differs from the static type, which follows analyzer 3.6.2:
    /// the analyzer joins the `Null` of a `return;` with the `yield`s and gives
    /// `dynamic` to a generator without any; the CFE ignores the `return;` and
    /// gives `Null`. By function (`ast::FunctionId`).
    pub function_runtime_types: std::collections::HashMap<ast::FunctionId, TypeId>,
    /// Type arguments chosen for each generic call (function, method, static,
    /// `call`), explicit or inferred, by the offset of the start of the argument
    /// list (`ast::Arguments::span`). It is outside the type of any node
    /// (`id(5)` has type `Object?`, but the instantiation `<Object?>` only
    /// appears here) and is what the backend reifies.
    pub instantiations: std::collections::HashMap<usize, Box<[TypeId]>>,
    /// The type arguments of the implicit instantiation of a generic function
    /// tear-off in a non-generic function context (`int Function(int) f = id;`),
    /// by the tear-off expression: the closure has the instantiated type and
    /// carries the arguments, as in the VM.
    pub tearoff_instantiations: std::collections::HashMap<ast::ExprId, Box<[TypeId]>>,
    /// The generic type that each expression of [`Self::tearoff_instantiations`]
    /// has before the instantiation, with the promotions of the flow: its static
    /// type is the one after it.
    pub instantiated_functions: std::collections::HashMap<ast::ExprId, TypeId>,
    /// The type of each pattern that exhaustiveness reads (the analyzer's
    /// `PatternConverter`, `an611:src/generated/exhaustiveness.dart:520-680`):
    /// the declared type of a variable (also of one that an assignment pattern
    /// writes, `AssignedVariablePattern`), the written type of a wildcard or a
    /// cast, the required type of an object, list (`List<E>`) or map
    /// (`Map<K, V>`) pattern.
    pub pattern_types: std::collections::HashMap<ast::PatternId, TypeId>,
    /// The type to which an initializer of static type `dynamic` is converted
    /// before the pattern of a declaration or an assignment matches it, by the
    /// outermost pattern: the greatest closure of the pattern's schema
    /// (`needsCoercion` in `analyzePatternVariableDeclaration` and
    /// `analyzePatternAssignment` of the CFE's `TypeAnalyzer`).
    pub pattern_coercions: std::collections::HashMap<ast::PatternId, TypeId>,
    /// The type of the extension property read by an object pattern field
    /// (`ExtensionKey`), by the field's subpattern.
    pub extension_fields: std::collections::HashMap<ast::PatternId, TypeId>,
    /// The type arguments of the extension of each access resolved to a
    /// member of a generic extension (`pair.argList4` with `E4<T> on Pair<T,
    /// T>` and a `Pair<int, double>` gives `T = num`): what inference
    /// solved, which a backend reifies instead of matching the `on` type
    /// itself.
    pub extension_arguments: std::collections::HashMap<ast::ExprId, Box<[TypeId]>>,
    /// The other accessor of a compound target, the read of a property or the
    /// write of an index, when an extension or an extension type declares one of
    /// the two. Each accessor has its own declaring type, which may be an
    /// ordinary class that the extension type implements.
    pub compound_extension_members:
        std::collections::HashMap<ast::ExprId, (Resolved, Box<[TypeId]>)>,
    /// The accessor that a compound target reads, a property or a name, when it is a
    /// getter and the target resolves to another declaration, the setter. Not when one
    /// of the two is of an extension or of an extension type: that one is in
    /// [`Self::compound_extension_members`].
    pub compound_getters: std::collections::HashMap<ast::ExprId, Resolved>,
    /// Instantiation of the extension selected for a pattern getter or operator.
    pub pattern_extension_arguments: std::collections::HashMap<ast::PatternId, Box<[TypeId]>>,
    /// Patterns whose written type does not resolve (`InvalidType`): the
    /// analyzer does not check the exhaustiveness of the `switch` that contains
    /// them.
    pub invalid_patterns: std::collections::HashSet<ast::PatternId>,
    /// The matched type (`matchedValueType`) of each pattern, already promoted by
    /// pattern flow (previous `switch` cases, `&&`, `?`): what the analyzer
    /// stores in `DartPatternImpl.matchedValueType` and `ConstantVerifier` reads
    /// (`constant_pattern_never_matches_value_type`).
    pub matched_types: std::collections::HashMap<ast::PatternId, TypeId>,
    /// The function expressions whose context type was a function type
    /// (`FunctionExpressionImpl.wasFunctionTypeSupplied`, the analyzer's
    /// `FunctionExpressionResolver`: `contextType is FunctionType`), by
    /// function id.
    pub with_function_type: std::collections::HashSet<ast::FunctionId>,
    /// The resolved type of each type annotation in the bodies (the analyzer's
    /// `TypeAnnotation.type`): `is`, `as`, `catch`, local variable, type
    /// argument.
    pub annotation_types: std::collections::HashMap<ast::TypeId, TypeId>,
    /// The declaration (the name offset) of the local that each assignment
    /// pattern variable writes (`AssignedVariablePattern.element`), with local
    /// recording on.
    pub pattern_declarations: std::collections::HashMap<ast::PatternId, usize>,
    /// The expressions that the analyzer's resolver replaces with an
    /// `ImplicitCallReference` (`_insertImplicitCallReference`,
    /// `resolver.dart:4085-4142`): an object of a non-nullable interface type
    /// with a `call` method, in a context that accepts a function. The shape
    /// (cascade target, branch of `?:`, operand of `??`) is left to the reader,
    /// through the tree.
    pub implicit_calls: std::collections::HashSet<ast::ExprId>,
    /// The type arguments of the implicit instantiation of a generic `call`
    /// that an expression of [`Self::implicit_calls`] refers to
    /// (`int Function(int) f = object;`), by that expression.
    pub implicit_call_instantiations: std::collections::HashMap<ast::ExprId, Box<[TypeId]>>,
    /// The values that no expression has and that become a function when they
    /// are written: the element of a `for`-`in`, by the iterable, and the result
    /// of the operator of `x op= e`, `++x` and `x++`, by that expression. Only
    /// for a backend: the analyzer does not convert them.
    pub written_functions: std::collections::HashMap<ast::ExprId, WrittenFunction>,
    /// The values that the call `value(…)` goes through, when the `call` of `value` is
    /// a getter. Only in a compilation, and not where the resolution of the call and the
    /// type of `value` are enough for a backend: the getter is of an extension or of an
    /// extension type, and gives a value called as it is.
    pub called_values: std::collections::HashMap<ast::ExprId, CalledValues>,
    /// The type of what `value(…)` calls when the `call` of `value` is a getter and the
    /// call has no entry in [`Self::called_values`]: that of what the getter gives, which
    /// is not the one of `value`.
    pub called_types: std::collections::HashMap<ast::ExprId, TypeId>,
    /// The type of the parameter that receives each argument (the
    /// `staticParameterElement.type`), by the argument expression (the value of
    /// a named argument): that of the already instantiated invoked type. Of an
    /// operator (`a + b`, `a += b`, `a[b]`, `a[b] = c`), only the operand of
    /// type `dynamic`, which a backend converts to it, and, in a compilation, the
    /// one of a parameter that takes a function; also the value of a pattern
    /// assignment whose schema takes one, with that schema. A relational pattern
    /// also records the parameter of an extension operator and, for a backend, of any
    /// operator but `==`: a pattern before it may promote the matched value. That of an
    /// extension is there for a backend only when the operand is cast to it. The index of a
    /// compound assignment has the parameter of `[]`. The same for the `a` of an explicit
    /// `Ext(a)`, with the type the extension is on. And the element, key or
    /// value of type `dynamic` of a literal whose context a pattern gives in
    /// part (`var [(int a, _)] = [d]`): the type of the literal is of `dynamic`,
    /// but the element is converted to the type in this table.
    pub parameter_types: std::collections::HashMap<ast::ExprId, TypeId>,
    /// The `writeType` of each assignment (simple and compound), by the
    /// assignment expression; of `++` and `--`, only when the operator gives
    /// `dynamic`. A `dynamic` value (of the right side of `=` and `??=`, or the
    /// result of the operator) is converted to it before the write.
    pub write_types: std::collections::HashMap<ast::ExprId, TypeId>,
    /// The type that `[]=` takes for the `dynamic` index of a compound assignment
    /// (`a[i] op= v`, `a[i]++`, `a[i] ??= v`), by the index expression. The
    /// write converts the index to it again: `parameter_types` has that of `[]`.
    pub index_write_types: std::collections::HashMap<ast::ExprId, TypeId>,
    /// The index of a compound assignment that `[]`, `[]=` or both take as a
    /// function, by the index expression. It is evaluated once, without
    /// conversion, and each operator converts the value for itself. Only for a
    /// backend, which then does not find the index in [`Self::implicit_calls`].
    pub index_functions: std::collections::HashMap<ast::ExprId, IndexFunctions>,
    /// What the code of a literal or local function knows when it starts, where it
    /// knows something (`if (x is String) return () => x.length;`).
    pub entry_promotions: std::collections::HashMap<ast::FunctionId, EntryPromotions>,
    /// The exhaustive `switch` statements without a `default`, by the expression of the
    /// value, whose following code is only sound because one of the cases ran: no case
    /// reaches it and the function has no value to give, or they all assign a variable
    /// or test a type. A program that is reloaded may have an object of no case.
    pub trusted_switches: std::collections::HashSet<ast::ExprId>,
    /// The reads of a promoted variable that another function may write, and of a
    /// promoted property of one: the value is checked where it is read. Only for a
    /// backend, and without the reads in a place that takes any value.
    pub checked_reads: std::collections::HashMap<ast::ExprId, CheckedRead>,
    /// The `PatternField.element` of each object pattern field that found a
    /// member, by the field's subpattern.
    pub field_elements: std::collections::HashMap<ast::PatternId, Resolved>,
    /// The `RelationalPattern.element` (the operator found in the matched type),
    /// by the relational pattern.
    pub relational_operators: std::collections::HashMap<ast::PatternId, Resolved>,
    /// The `x++`/`--x` whose implicit `1` is a `double`: the CFE infers it as a
    /// literal in the context of the operator's parameter (`operator +(double)`).
    pub double_increments: std::collections::HashSet<ast::ExprId>,
    /// By compound assignment, `++` or `--` whose operator is declared in an
    /// extension type, and for a backend also in a generic class: the type read
    /// from the target, which is the receiver of the operator. The target itself
    /// has no recorded type when it is a local.
    pub compound_receivers: std::collections::HashMap<ast::ExprId, TypeId>,
    /// For a backend, by the target of a compound assignment, `++` or `--` that is a
    /// local: the type read from it, with the promotions. That node has no recorded type.
    pub compound_reads: std::collections::HashMap<ast::ExprId, TypeId>,
    /// The type that the target of a redirecting factory creates (`B<int>` for
    /// `factory A(int x) = B;`), by the written type: the class with the
    /// written type arguments or the inferred ones. For a backend, those that
    /// the CFE gives.
    pub redirect_types: std::collections::HashMap<ast::TypeId, TypeId>,
    /// Of each `await e`: `flatten(S)`, with `S` the type of `e`, and whether a backend
    /// tests that the value is a `Future` of that before awaiting it (the CFE's
    /// `AwaitExpression.runtimeCheckType`); a value that is not is the result itself.
    pub awaits: std::collections::HashMap<ast::ExprId, (TypeId, bool)>,
}

impl UnitBodyTypes {
    /// What the compound target `e`, a property or a name, reads. An expression that
    /// is not the target of one reads what it resolves to.
    pub fn read_accessor(&self, e: ast::ExprId) -> Option<&Resolved> {
        let other = self.compound_extension_members.get(&e).map(|(r, _)| r);
        (self.compound_getters.get(&e))
            .or(other)
            .or_else(|| self.get_resolved(e))
    }

    pub fn extension_arguments_at(&self, site: ExtensionSite) -> Option<&[TypeId]> {
        match site {
            ExtensionSite::Expression(e) => self.extension_arguments.get(&e),
            ExtensionSite::Pattern(p) => self.pattern_extension_arguments.get(&p),
            ExtensionSite::Compound(e) => self
                .compound_extension_members
                .get(&e)
                .map(|(_, args)| args),
            ExtensionSite::Called(e, i) => (self.called_values.get(&e))
                .and_then(|called| called.values.get(i))
                .map(|value| &value.extension_arguments),
            ExtensionSite::Lexical => None,
        }
        .map(Box::as_ref)
    }

    /// Creates side tables allocated with the exact size of the unit's AST expressions.
    pub fn new(num_exprs: usize, fallback_type: TypeId) -> Self {
        Self {
            static_types: Vec::new(),
            resolved: Vec::new(),
            lazy: (num_exprs > 0).then_some((num_exprs as u32, fallback_type)),
            local_types: std::collections::HashMap::new(),
            local_declarations: std::collections::HashMap::new(),
            metadata_local_declarations: std::collections::HashMap::new(),
            metadata_member_constants: std::collections::HashMap::new(),
            with_function_type: std::collections::HashSet::new(),
            annotation_types: std::collections::HashMap::new(),
            pattern_declarations: std::collections::HashMap::new(),
            invalid_types: std::collections::HashSet::new(),
            function_runtime_types: std::collections::HashMap::new(),
            instantiations: std::collections::HashMap::new(),
            tearoff_instantiations: std::collections::HashMap::new(),
            instantiated_functions: std::collections::HashMap::new(),
            pattern_types: std::collections::HashMap::new(),
            pattern_coercions: std::collections::HashMap::new(),
            extension_fields: std::collections::HashMap::new(),
            extension_arguments: std::collections::HashMap::new(),
            compound_extension_members: Default::default(),
            compound_getters: Default::default(),
            pattern_extension_arguments: std::collections::HashMap::new(),
            invalid_patterns: std::collections::HashSet::new(),
            matched_types: std::collections::HashMap::new(),
            implicit_calls: std::collections::HashSet::new(),
            implicit_call_instantiations: std::collections::HashMap::new(),
            written_functions: std::collections::HashMap::new(),
            called_values: std::collections::HashMap::new(),
            called_types: std::collections::HashMap::new(),
            parameter_types: std::collections::HashMap::new(),
            write_types: std::collections::HashMap::new(),
            index_write_types: std::collections::HashMap::new(),
            index_functions: std::collections::HashMap::new(),
            entry_promotions: std::collections::HashMap::new(),
            trusted_switches: std::collections::HashSet::new(),
            checked_reads: std::collections::HashMap::new(),
            field_elements: std::collections::HashMap::new(),
            relational_operators: std::collections::HashMap::new(),
            double_increments: std::collections::HashSet::new(),
            compound_receivers: std::collections::HashMap::new(),
            compound_reads: std::collections::HashMap::new(),
            redirect_types: std::collections::HashMap::new(),
            awaits: std::collections::HashMap::new(),
        }
    }

    /// Whether the table is as [`Self::new`] (with `lazy`, the expression
    /// count and fallback it was given) left it: nothing written.
    pub fn is_fresh(&self, lazy: Option<(u32, TypeId)>) -> bool {
        self.lazy == lazy
            && self.static_types.is_empty()
            && self.resolved.is_empty()
            && self.local_types.is_empty()
            && self.local_declarations.is_empty()
            && self.metadata_local_declarations.is_empty()
            && self.metadata_member_constants.is_empty()
            && self.with_function_type.is_empty()
            && self.annotation_types.is_empty()
            && self.pattern_declarations.is_empty()
            && self.invalid_types.is_empty()
            && self.function_runtime_types.is_empty()
            && self.instantiations.is_empty()
            && self.tearoff_instantiations.is_empty()
            && self.instantiated_functions.is_empty()
            && self.pattern_types.is_empty()
            && self.pattern_coercions.is_empty()
            && self.extension_fields.is_empty()
            && self.extension_arguments.is_empty()
            && self.compound_extension_members.is_empty()
            && self.compound_getters.is_empty()
            && self.pattern_extension_arguments.is_empty()
            && self.invalid_patterns.is_empty()
            && self.matched_types.is_empty()
            && self.implicit_calls.is_empty()
            && self.implicit_call_instantiations.is_empty()
            && self.written_functions.is_empty()
            && self.called_values.is_empty()
            && self.called_types.is_empty()
            && self.parameter_types.is_empty()
            && self.write_types.is_empty()
            && self.index_write_types.is_empty()
            && self.index_functions.is_empty()
            && self.entry_promotions.is_empty()
            && self.trusted_switches.is_empty()
            && self.checked_reads.is_empty()
            && self.field_elements.is_empty()
            && self.relational_operators.is_empty()
            && self.double_increments.is_empty()
            && self.compound_receivers.is_empty()
            && self.compound_reads.is_empty()
            && self.redirect_types.is_empty()
            && self.awaits.is_empty()
    }

    /// Allocates the vectors of tables created lazily (see [`Self::new`]).
    fn materialize(&mut self) {
        if let Some((n, fallback)) = self.lazy.take() {
            self.static_types = vec![fallback; n as usize];
            self.resolved = vec![None; n as usize];
        }
    }

    /// The number of expressions these tables cover: zero for a unit without
    /// tables (an SDK unit whose bodies are not inferred).
    pub fn expression_count(&self) -> usize {
        match self.lazy {
            Some((n, _)) => n as usize,
            None => self.static_types.len(),
        }
    }

    /// The unit has tables (its bodies may be inferred).
    pub fn has_tables(&self) -> bool {
        self.expression_count() > 0
    }

    /// The resolved targets recorded, in expression order.
    pub fn resolved_targets(&self) -> impl Iterator<Item = (ast::ExprId, &Resolved)> + '_ {
        self.resolved
            .iter()
            .enumerate()
            .filter_map(|(i, r)| r.as_ref().map(|r| (ast::ExprId(i as u32), r)))
    }

    /// Sets the static type of every expression to `ty` (the dump's
    /// "not visited" mark before inference).
    pub fn fill_types(&mut self, ty: TypeId) {
        self.materialize();
        self.static_types.fill(ty);
    }

    /// The type arguments of the implicit instantiation of tear-off `e` (see
    /// [`UnitBodyTypes::tearoff_instantiations`]).
    pub fn tearoff_instantiation(&self, e: ast::ExprId) -> Option<&[TypeId]> {
        self.tearoff_instantiations.get(&e).map(|a| &**a)
    }

    /// Records the type arguments of the generic call whose argument list
    /// starts at `offset`.
    pub fn set_instantiation(&mut self, offset: usize, args: Box<[TypeId]>) {
        self.instantiations.insert(offset, args);
    }

    /// Type arguments of the generic call whose argument list starts at
    /// `offset` (see [`UnitBodyTypes::instantiations`]).
    pub fn instantiation(&self, offset: usize) -> Option<&[TypeId]> {
        self.instantiations.get(&offset).map(|a| &**a)
    }

    /// The `T` written in `x.isA<T>()` of `dart:js_interop`: the type, its class or
    /// extension type and whether it takes null. An alias may supply the last two,
    /// so the name in the source is not enough.
    pub fn is_a_type(
        &self,
        table: &TypeTable,
        arguments: &ast::Arguments,
    ) -> Option<(TypeId, ClassId, bool)> {
        let written = arguments.type_args.first()?;
        let ty = *self
            .instantiation(arguments.span.start)
            .and_then(|args| args.first())
            .or_else(|| self.annotation_types.get(written))?;
        match table.get(ty) {
            Type::ExtensionType { decl, nullable, .. } => Some((ty, *decl, *nullable)),
            Type::Interface {
                class, nullable, ..
            } => Some((ty, *class, *nullable)),
            _ => None,
        }
    }

    /// Records the type of a local variable declared at `offset`.
    pub fn set_local_type(&mut self, offset: usize, ty: TypeId) {
        self.local_types.insert(offset, ty);
    }

    /// The runtime type of a generator function without a written return type,
    /// when it differs from the static one (see
    /// [`Self::function_runtime_types`]).
    pub fn function_runtime_type(&self, f: ast::FunctionId) -> Option<TypeId> {
        self.function_runtime_types.get(&f).copied()
    }

    /// Type of the local variable declared at `offset` (the name's).
    pub fn local_type(&self, offset: usize) -> Option<TypeId> {
        self.local_types.get(&offset).copied()
    }

    /// Sets the static type of an expression.
    pub fn set_type(&mut self, expr: ast::ExprId, ty: TypeId) {
        let idx = expr.0 as usize;
        if idx < self.expression_count() {
            self.materialize();
            self.static_types[idx] = ty;
        }
    }

    /// Gets the static type associated with an expression.
    pub fn get_type(&self, expr: ast::ExprId) -> Option<TypeId> {
        match self.lazy {
            Some((n, fallback)) => ((expr.0) < n).then_some(fallback),
            None => self.static_types.get(expr.0 as usize).copied(),
        }
    }

    /// Records the semantic resolution of an expression.
    pub fn set_resolved(&mut self, expr: ast::ExprId, target: Resolved) {
        let idx = expr.0 as usize;
        if idx < self.expression_count() {
            self.materialize();
            self.resolved[idx] = Some(target);
        }
    }

    /// Offset of the name in the declaration of the local that `expr` references, when
    /// inference recorded locals (see [`UnitBodyTypes::local_declarations`]).
    pub fn local_declaration(&self, expr: ast::ExprId) -> Option<usize> {
        self.local_declarations.get(&expr).copied()
    }

    /// Gets the resolved semantic target of an expression.
    pub fn get_resolved(&self, expr: ast::ExprId) -> Option<&Resolved> {
        self.resolved.get(expr.0 as usize).and_then(|r| r.as_ref())
    }
}

impl UnitBodyTypes {
    /// The name in the type literal `p.dynamic` or `p.Never`, with `p` an import prefix:
    /// `dart:core`'s two names without an element, so `e` has no resolution.
    pub fn prefixed_core_type<'n>(
        &self,
        ast: &ast::Ast,
        interner: &'n dartforge_intern::Interner,
        e: ast::ExprId,
    ) -> Option<&'n str> {
        let ast::ExprKind::Property { target, name, .. } = &ast.expr(e).kind else {
            return None;
        };
        let name = interner.resolve(name.sym);
        (matches!(name, "dynamic" | "Never")
            && matches!(self.get_resolved(*target), Some(Resolved::Prefix(_)))
            && self.get_resolved(e).is_none())
        .then_some(name)
    }
}

/// Set of all body side tables of all units of the program.
#[derive(Debug, Clone, Default)]
pub struct BodyTypes {
    /// Tables indexed by the unit's index in `Program::units`.
    pub units: Vec<UnitBodyTypes>,
    /// The extensions chosen when resolving a member (the `ImportsTracking`'s
    /// `notifyExtensionUsed`), by the library in which the resolution happened.
    pub used_extensions: std::collections::HashSet<(
        dartforge_elements::model::LibraryId,
        dartforge_elements::model::ExtensionId,
    )>,
}

impl BodyTypes {
    /// `e`, to the left of a `.` in `unit`, starts at the prefix of a deferred
    /// import: whatever is read through it throws until the library is loaded,
    /// so it is no constant, not even a `const` of that library.
    pub fn through_deferred_prefix(
        &self,
        program: &dartforge_elements::model::Program,
        unit: dartforge_elements::model::UnitId,
        e: ast::ExprId,
    ) -> bool {
        let source = program.unit(unit);
        let imports = &program.library(source.library).imports;
        if !imports.iter().any(|i| i.deferred) {
            return false;
        }
        let mut e = e;
        loop {
            match &source.ast.expr(e).kind {
                ast::ExprKind::Property { target, .. }
                | ast::ExprKind::TypeArguments { target, .. } => e = *target,
                ast::ExprKind::Identifier(name) => {
                    let local = matches!(
                        (self.units.get(unit.0 as usize)).and_then(|u| u.get_resolved(e)),
                        Some(Resolved::Local(_) | Resolved::Parameter { .. })
                    );
                    let prefix = Some(name.sym);
                    return !local && imports.iter().any(|i| i.deferred && i.prefix == prefix);
                }
                _ => return false,
            }
        }
    }
}

/// A local (variable, parameter or local function) visible at a point of
/// the body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibleLocal {
    pub name: SymbolId,
    /// Declared type (written or inferred from the initializer).
    pub ty: TypeId,
    /// Offset of the name in the declaration.
    pub offset: usize,
    /// Declared as a local function (`void f() {}` inside a body).
    pub function: bool,
}

/// The lexical scope captured at the probed identifier (see
/// [`crate::BodyInferrer::scope_probe`]): what the LSP offers when
/// completing a simple name, from the same scope stack that resolves names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProbedScope {
    /// Visible locals, from innermost to outermost; a shadowed name appears only
    /// once (the innermost declaration).
    pub locals: Vec<VisibleLocal>,
    /// Type parameters visible by name.
    pub type_parameters: Vec<(SymbolId, TypeParamId)>,
    /// Class (or mixin, enum, extension type) of the enclosing member.
    pub class: Option<ClassId>,
    /// Extension of the enclosing member.
    pub extension: Option<ExtensionId>,
    /// Without `this`: static member, top level or factory constructor.
    pub the_static: bool,
    /// Type of `this`, when there is one.
    pub this_type: Option<TypeId>,
    /// Library of the body.
    pub library: Option<LibraryId>,
}
