//! The `ConstantVisitor` and `_InstanceCreationEvaluator` of analyzer 6.11
//! (`src/dart/constant/evaluation.dart`): evaluation of constant
//! expressions, with the same errors (`InvalidConstant`), the same positions
//! and the same marks (`avoidReporting`, `isUnresolved`,
//! `isRuntimeException`).
//!
//! **On the safe side.** Anything that depends on information that this
//! pass's inference did not produce (bodies and initializers of libraries
//! that were not inferred, like the SDK's) becomes a valid unknown value
//! (`validWithUnknownValue`): no error is proven about it.

use super::value::{Exception, Field, Function, InstanceState, Value, the_text};
use crate::constant::SymbolValue;
use crate::resolve::OutlineTypes;
use crate::resolved::{BodyTypes, MemberRef, Resolved};
use crate::subtyping::{SubtypeEnv, is_subtype};
use crate::table::{CoreTypes, Type, TypeId, TypeParamId, TypeTable};
use dartforge_diagnostics::{Code, Span, codes::compile_time_error as c};
use dartforge_elements::environment::{CompilationEnvironment, EnvironmentInteger};
use dartforge_elements::model::{
    ClassId, ClassKind, Element, FunctionElementId, FunctionKind, FunctionRef, LibraryId, Program,
    TypedefId, UnitId, VariableId, VariableRef,
};
use dartforge_frontend::ast::{self, BinaryOp, CollectionElement, ExprId, ExprKind, UnaryOp};
use dartforge_intern::{Interner, SymbolId};
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

/// The keys of a constant map being built ([`Engine::build_map`]), by
/// position. Two primitive constants are equal when their types and values
/// are, so their lookup is a hash; comparing each new key with every previous
/// one was quadratic (constant maps with thousands of entries in real
/// packages: `Engine::compare_states` took most of the front end of
/// new_sali/backend).
#[derive(Default)]
pub(super) struct KeyIndex {
    primitive: HashMap<(TypeId, PrimitiveKey), usize>,
    /// The keys that are not primitive, and the constant variables of unknown
    /// value, each equal to itself only.
    other: Vec<usize>,
    /// `double`, when the keys are those of a constant set or map on the web
    /// ([`KeyIndex::for_constants`]).
    web_double: Option<TypeId>,
}

impl KeyIndex {
    /// The index of the elements of a constant set or the keys of a constant
    /// map. On the web (`TypeTable::web_target`) a number is a JavaScript
    /// number, as in the CFE there (`JsConstantIntFolder`: `0` is the
    /// constant `0.0`): `1` and `1.0` are the same key, and so are `(1,)` and
    /// `(1.0,)`. Two keys are the same when they are `==`, which the
    /// specification forbids in one constant set or map ("Sets", "Maps"):
    /// `-0.0` is `0` too, and `(-0.0,)` is `(0,)` ([`Engine::web_key_equal`]).
    /// `dart2js` and `dartdevc` (3.6.2 and 3.14.5) refuse `const {1, 1.0}` as
    /// a duplicate but take `const {-0.0: 1, 0: 2}` (UP218).
    pub(super) fn for_constants(engine: &Engine<'_>) -> Self {
        KeyIndex {
            web_double: engine.table.web_target.then_some(engine.core.double),
            ..KeyIndex::default()
        }
    }

    /// The position of the value equal to `k` ([`Engine::equal`], or on the
    /// web the [`Engine::equal_in`] of [`KeyIndex::for_constants`]) among
    /// those indexed, `at(p)` being the value at `p`: a primitive by hash, any
    /// other by comparison with the other non-primitive values only (a
    /// primitive is never equal to them).
    pub(super) fn find<'v>(
        &self,
        engine: &mut Engine<'_>,
        k: &Value,
        at: impl Fn(usize) -> &'v Value,
    ) -> Option<usize> {
        if let Some(key) = primitive_key(k, self.web_double) {
            return self.primitive.get(&key).copied();
        }
        if k.state.unknown() && k.variable.is_none() {
            return None;
        }
        let web = self.web_double.is_some();
        self.other.iter().copied().find(|&p| match web {
            true => engine.web_key_equal(at(p), k),
            false => engine.equal_in(at(p), k, false),
        })
    }

    pub(super) fn add(&mut self, k: &Value, position: usize) {
        match primitive_key(k, self.web_double) {
            Some(key) => {
                self.primitive.insert(key, position);
            }
            None if k.state.unknown() && k.variable.is_none() => {}
            None => self.other.push(position),
        }
    }
}

/// The value of a known primitive constant, as [`Engine::equal`] compares it.
#[derive(PartialEq, Eq, Hash)]
enum PrimitiveKey {
    Bool(bool),
    Int(i64),
    Double(u64),
    Str(super::value::Text),
    Symbol(SymbolValue),
    Null,
}

/// With `web_double`, an `int` is the `double` of the same value (see
/// [`KeyIndex::for_constants`]).
fn primitive_key(v: &Value, web_double: Option<TypeId>) -> Option<(TypeId, PrimitiveKey)> {
    if let Some(double) = web_double {
        match v.state {
            InstanceState::Int(Some(i)) => {
                return Some((double, PrimitiveKey::Double((i as f64).to_bits())));
            }
            // `-0.0 == 0.0`: one key.
            InstanceState::Double(Some(d)) => {
                let d = if d == 0.0 { 0.0 } else { d };
                return Some((double, PrimitiveKey::Double(d.to_bits())));
            }
            _ => {}
        }
    }
    let key = match &v.state {
        InstanceState::Bool(Some(b)) => PrimitiveKey::Bool(*b),
        InstanceState::Int(Some(i)) => PrimitiveKey::Int(*i),
        InstanceState::Double(Some(d)) => PrimitiveKey::Double(d.to_bits()),
        InstanceState::Str(Some(t)) => PrimitiveKey::Str(t.clone()),
        InstanceState::Symbol(Some(s)) => PrimitiveKey::Symbol(s.clone()),
        InstanceState::Null { .. } => PrimitiveKey::Null,
        _ => return None,
    };
    Some((v.ty, key))
}
use std::rc::Rc;

/// `InvalidConstant`.
#[derive(Clone, Debug)]
pub struct Invalid {
    pub code: Code,
    pub unit: UnitId,
    pub span: Span,
    pub args: Vec<String>,
    pub avoid_report: bool,
    pub unresolved: bool,
    pub exception: bool,
    /// Reported where it is, once, even inside a constructor that a creation
    /// evaluates (the CFE's `createExpressionErrorConstant`), and not at the
    /// creation.
    pub at_the_node: bool,
    /// `contextMessages`: unit, range and text (the unit decides the file of the
    /// message when the error is reported).
    pub context: Vec<(UnitId, Span, String)>,
}

/// `Constant`: a valid value or an error.
#[derive(Clone, Debug)]
pub enum Constant {
    Value(Value),
    Invalid(Box<Invalid>),
}

impl Constant {
    pub fn value(&self) -> Option<&Value> {
        match self {
            Constant::Value(v) => Some(v),
            Constant::Invalid(_) => None,
        }
    }
}

/// The state of `ConstantVisitor`: the unit of the expression, the lexical
/// environment of the parameters (`_lexicalEnvironment`) and that of the
/// type parameters (`_lexicalTypeEnvironment`, which also does the class
/// substitution).
#[derive(Clone)]
pub struct Ctx {
    pub unit: UnitId,
    pub lib: LibraryId,
    pub lexical: Option<Rc<HashMap<SymbolId, Value>>>,
    pub types: Option<Rc<HashMap<TypeParamId, TypeId>>>,
    /// The visitor's reporter is the `ConstantVerifier`'s (and not one that
    /// discards): the errors of `_valueOf` come out.
    pub report: bool,
    /// The operand of a relational pattern, the key of a map pattern or a field of
    /// [`Engine::fields_of_any_form`]: for a compiler, what is not evaluated in it may be
    /// any expression.
    pub of_pattern: bool,
}

impl Ctx {
    pub fn simple(unit_id: UnitId, lib: LibraryId) -> Ctx {
        Ctx {
            unit: unit_id,
            lib,
            lexical: None,
            types: None,
            report: false,
            of_pattern: false,
        }
    }
}

#[derive(Clone)]
enum VarState {
    InProgress,
    Ready(Constant),
}

/// Location and static type of an evaluated argument.
type ArgumentTarget = (UnitId, Span, TypeId);
/// A named constant argument with its optional source target.
type NamedConstantArgument = (SymbolId, Value, Option<ArgumentTarget>);
/// Exhaustiveness witnesses indexed by their switch location.
type SwitchWitnesses = HashMap<(UnitId, usize), Vec<Vec<super::exhaustiveness::WitnessPart>>>;

/// The evaluation engine (`ConstantEvaluationEngine` with the results stored
/// in the elements).
pub struct Engine<'a> {
    pub program: &'a Program,
    pub interner: &'a Interner,
    pub table: &'a mut TypeTable,
    pub core: &'a CoreTypes,
    pub outline: &'a OutlineTypes,
    pub body: &'a BodyTypes,
    /// Libraries whose bodies (and initializers) were inferred.
    pub the_inferred: &'a HashSet<LibraryId>,
    /// The declarations of the compilation: those of the program, unless the caller has
    /// others.
    pub environment: Option<&'a CompilationEnvironment>,
    vars: HashMap<VariableId, VarState>,
    vars_stack: Vec<VariableId>,
    cyclic: HashSet<VariableId>,
    /// Default values already evaluated, by expression.
    patterns: HashMap<(UnitId, ExprId), Constant>,
    /// The default values being evaluated ([`Self::default_value`]).
    defaults_in_progress: HashSet<(UnitId, ExprId)>,
    /// The local constants of each unit, by the name's offset, computed once
    /// ([`Self::declared_constant`]).
    unit_locals: std::cell::RefCell<HashMap<UnitId, HashMap<usize, LocalConstant>>>,
    locals: HashMap<(UnitId, usize), Option<Constant>>,
    /// Constructors being evaluated (cycle: `isCycleFree` false).
    constructors_in_progress: Vec<FunctionElementId>,
    /// The constant dependency graph and who is in a cycle
    /// ([`super::cycles::compute`], before each library's verifier).
    pub graph: super::cycles::State,
    /// Direct positional arguments of a constant creation: their
    /// `genericError` is `CONST_WITH_NON_CONSTANT_ARGUMENT`.
    creation_args: HashSet<(UnitId, ExprId)>,
    /// Errors reported by the visitor itself (`_valueOf`) when `relatar`.
    pub reports: Vec<Invalid>,
    /// The errors [`Invalid::at_the_node`] already reported, by offset.
    pub(super) reported_nodes: HashSet<(UnitId, usize)>,
    /// Analyzer 3.6.2 would throw here (exhaustiveness, see
    /// [`crate::table::TypeTable::without_default_type`]).
    pub analyzer_break: bool,
    /// When `Some`, the verifier stores here, by (unit, offset of the
    /// `switch`), the witnesses with parts of each `non_exhaustive_switch_*`
    /// (the analyzer's `diagnostic.data`, used by `AddMissingSwitchCases`).
    pub witnesses: Option<SwitchWitnesses>,
    /// Offsets of the names of formal parameters, per inferred unit (inference
    /// resolves a read of a parameter as that of a local).
    parameters: std::cell::RefCell<HashMap<UnitId, HashSet<usize>>>,
    /// Native folding keeps double interpolation unknown until its exact
    /// runtime formatting contract can be reproduced at compile time.
    pub conservative_string_interpolation: bool,
    /// The evaluation in the order of the front end, which decides what a cycle is
    /// ([`super::replay`]).
    pub(super) replay: Option<Box<super::replay::Replay>>,
    /// How many values with [`Value::unread`] were given: one that is not known and comes
    /// from them is not either.
    unread: usize,
    /// How many values that are not known were given. An expression that the program runs
    /// is its value only if this did not change: a constant that is accepted does not
    /// fail, which is how what fails is left out, and the expression may.
    pub unknown_values: usize,
    /// What [`Engine::compare`] said of the shared parts of the two values that are being
    /// compared, by their addresses.
    compared: Option<HashMap<(usize, usize, bool), Option<bool>>>,
    sym_identical: Option<SymbolId>,
    sym_length: Option<SymbolId>,
    sym_from_environment: Option<SymbolId>,
    sym_has_environment: Option<SymbolId>,
    sym_default_value: Option<SymbolId>,
}

type R = Constant;

impl<'a> Engine<'a> {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        program: &'a Program,
        interner: &'a Interner,
        table: &'a mut TypeTable,
        core: &'a CoreTypes,
        outline: &'a OutlineTypes,
        body: &'a BodyTypes,
        the_inferred: &'a HashSet<LibraryId>,
    ) -> Self {
        Engine {
            program,
            interner,
            table,
            core,
            outline,
            body,
            the_inferred,
            environment: program.compilation_environment.as_deref(),
            vars: HashMap::new(),
            vars_stack: Vec::new(),
            cyclic: HashSet::new(),
            patterns: HashMap::new(),
            defaults_in_progress: HashSet::new(),
            unit_locals: std::cell::RefCell::new(HashMap::new()),
            locals: HashMap::new(),
            constructors_in_progress: Vec::new(),
            graph: super::cycles::State::default(),
            creation_args: HashSet::new(),
            reports: Vec::new(),
            reported_nodes: HashSet::new(),
            analyzer_break: false,
            witnesses: None,
            parameters: std::cell::RefCell::new(HashMap::new()),
            conservative_string_interpolation: false,
            replay: None,
            unread: 0,
            unknown_values: 0,
            compared: None,
            sym_identical: interner.lookup("identical"),
            sym_length: interner.lookup("length"),
            sym_from_environment: interner.lookup("fromEnvironment"),
            sym_has_environment: interner.lookup("hasEnvironment"),
            sym_default_value: interner.lookup("defaultValue"),
        }
    }

    // -- Access --------------------------------------------------------------

    pub fn ast(&self, u: UnitId) -> &'a ast::Ast {
        &self.program.unit(u).ast
    }

    pub fn span(&self, u: UnitId, e: ExprId) -> Span {
        self.ast(u).expr(e).span
    }

    /// Whether `e` names `identical` of `dart:core`, also through a prefix.
    pub fn core_identical(&self, u: UnitId, e: ExprId) -> bool {
        let Some(Resolved::Element(Element::Function(f))) = self.resolved(u, e) else {
            return false;
        };
        let f = self.program.function(*f);
        f.class.is_none()
            && Some(f.name) == self.sym_identical
            && Some(f.library) == self.core.core_library
    }

    fn inferred_(&self, u: UnitId) -> bool {
        self.the_inferred.contains(&self.program.unit(u).library)
    }

    /// The resolved type of the annotation `ty` written in `u`, when recorded.
    fn recorded_type(&self, u: UnitId, ty: ast::TypeId) -> Option<TypeId> {
        let in_body =
            (self.body.units.get(u.0 as usize)).and_then(|b| b.annotation_types.get(&ty).copied());
        in_body.or_else(|| self.outline.written_types.get(&(u, ty)).copied())
    }

    /// Static type of `e` (`dynamic` in a unit that was not inferred).
    pub fn the_static(&self, u: UnitId, e: ExprId) -> TypeId {
        self.body
            .units
            .get(u.0 as usize)
            .and_then(|b| b.get_type(e))
            .unwrap_or(self.core.dynamic_)
    }

    pub fn resolved(&self, u: UnitId, e: ExprId) -> Option<&'a Resolved> {
        self.body
            .units
            .get(u.0 as usize)
            .and_then(|b| b.get_resolved(e))
    }

    /// What `e` reads: of a dot shorthand, for which inference records only the
    /// declaration of the context, the member or the constructor, as `D.name` has it.
    pub(super) fn denoted(&self, u: UnitId, e: ExprId) -> Option<Cow<'a, Resolved>> {
        match &self.ast(u).expr(e).kind {
            ExprKind::DotShorthand { name, .. } => match self.resolved(u, e) {
                Some(&Resolved::Element(Element::Class(k))) => {
                    super::shorthand_member(self.program, self.interner, k, name.sym)
                        .map(Cow::Owned)
                }
                _ => None,
            },
            _ => self.resolved(u, e).map(Cow::Borrowed),
        }
    }

    /// The static type of `e` is the recovery type (`InvalidType`): the invalid
    /// recorded type, or the local with an invalid initializer.
    pub(crate) fn invalid_type(&self, u: UnitId, e: ExprId) -> bool {
        self.body.units.get(u.0 as usize).is_some_and(|b| {
            b.invalid_types.contains(&e) || b.get_type(e).is_some_and(|t| self.table.is_invalid(t))
        })
    }

    pub fn sub(&mut self, a: TypeId, b: TypeId) -> bool {
        let mut env = SubtypeEnv::new(self.table, &self.outline.hierarchy, self.core);
        is_subtype(a, b, &mut env)
    }

    pub fn format(&self, t: TypeId) -> String {
        self.table.format(t, self.interner, self.program)
    }

    /// Without the alias (`getDisplayString()`): where the analyzer already
    /// passes text.
    pub fn format_without_alias(&self, t: TypeId) -> String {
        self.table
            .format_without_alias(t, self.interner, self.program)
    }

    /// `extensionTypeErasure`.
    pub fn erase(&mut self, t: TypeId) -> TypeId {
        let outline = self.outline;
        let program = self.program;
        let rep = |decl: ClassId, args: &[TypeId], table: &mut TypeTable| -> Option<TypeId> {
            let v = program.class(decl).representation?;
            let t = outline.variables[v.0 as usize].declared_type?;
            let params = &outline.classes[decl.0 as usize].type_params;
            if params.is_empty() || params.len() != args.len() {
                return Some(t);
            }
            let map: HashMap<TypeParamId, TypeId> =
                params.iter().copied().zip(args.iter().copied()).collect();
            Some(crate::ops::substitute(t, &map, table))
        };
        crate::ops::erase_extension_type(t, self.table, &rep)
    }

    /// `runtimeTypeMatch`: the object's type is a subtype of the erased type. What
    /// [`Engine::type_match`] does not know is no error.
    pub fn matches_type(&mut self, v: &Value, t: TypeId) -> bool {
        let matches = self.type_match(v, t);
        self.unknown_values += usize::from(matches.is_none());
        matches != Some(false)
    }

    /// Whether `v` is of type `t`; `None` when something that is not known of it
    /// decides. An object of type `dynamic` is an unresolved expression. A record is
    /// compared field by field: a field can be of more types than that of its
    /// constant (a number of the web) or of fewer (a value that is not known).
    fn type_match(&mut self, v: &Value, t: TypeId) -> Option<bool> {
        if v.ty == self.core.dynamic_ || matches!(v.state, InstanceState::Null { invalid: true }) {
            return None;
        }
        let t = self.erase(t);
        if self.sub(v.ty, t) {
            return Some(true);
        }
        if let InstanceState::Record { positional, named } = &v.state {
            return match self.table.get(t).clone() {
                Type::Record {
                    positional: types,
                    named: named_types,
                    ..
                } => {
                    let pairs = same_shape(positional, named, &types, &named_types);
                    let Some(pairs) = pairs else {
                        return Some(false);
                    };
                    let mut all = Some(true);
                    for (v, t) in pairs {
                        match self.type_match(v, t) {
                            Some(true) => {}
                            Some(false) => return Some(false),
                            None => all = None,
                        }
                    }
                    all
                }
                Type::FutureOr { arg, .. } => self.type_match(v, arg),
                _ => Some(false),
            };
        }
        if self.other_js_number(v).is_some_and(|ty| self.sub(ty, t)) {
            return (!v.state.unknown()).then_some(true);
        }
        // The analyzer compares the type of a value that it does not know either.
        let open = v.state.unknown() && (self.table.for_compile || v.unread);
        if open && self.may_be(v, t) {
            return None;
        }
        Some(false)
    }

    /// `v` where a value of type `t` is expected: one that is not known and may be of
    /// that type is from here on a value that is not known of the narrower of the two
    /// types. Of a record, each field.
    fn expected(&mut self, v: Value, t: TypeId) -> Value {
        let t = self.erase(t);
        if !self.table.for_compile || self.sub(v.ty, t) {
            return v;
        }
        if let InstanceState::Record { positional, named } = &v.state {
            let Type::Record {
                positional: types,
                named: named_types,
                ..
            } = self.table.get(t).clone()
            else {
                return v;
            };
            let Some(pairs) = same_shape(positional, named, &types, &named_types) else {
                return v;
            };
            let mut fields = Vec::with_capacity(pairs.len());
            for (v, t) in pairs {
                fields.push(self.expected(v.clone(), t));
            }
            let of_names = fields.split_off(positional.len());
            let named = named.iter().map(|(n, _)| *n).zip(of_names).collect();
            let mut x = self.record(fields, named);
            x.variable = v.variable;
            return x;
        }
        if !v.state.unknown() || !self.may_be(&v, t) {
            return v;
        }
        let own = crate::ops::non_nullable(v.ty, self.table);
        let narrow = if self.sub(own, t) { own } else { t };
        let mut x = self.unknown(narrow);
        x.variable = v.variable;
        x.of_sdk = v.of_sdk;
        x
    }

    /// The record of these fields, of their types.
    fn record(&mut self, positional: Vec<Value>, named: Vec<(SymbolId, Value)>) -> Value {
        let mut named_types: Vec<(SymbolId, TypeId)> =
            named.iter().map(|(n, v)| (*n, v.ty)).collect();
        named_types.sort_by_key(|(n, _)| *n);
        let typ = self.table.intern(Type::Record {
            positional: positional.iter().map(|v| v.ty).collect(),
            named: named_types.into_boxed_slice(),
            nullable: false,
        });
        Value::new(
            typ,
            InstanceState::Record {
                positional: Rc::new(positional),
                named: Rc::new(named),
            },
        )
    }

    /// Whether `v` is a value that is not known, of a type so wide that it may be a
    /// `bool`, a number or a text, which an operator of constants takes.
    fn open(&mut self, v: &Value) -> bool {
        let (bool_, num, string) = (self.core.bool_, self.core.num, self.core.string);
        self.table.for_compile
            && matches!(v.state, InstanceState::Generic { unknown: true, .. })
            && [bool_, num, string].into_iter().any(|t| self.may_be(v, t))
    }

    /// Whether `v`, which is not known, may be a NaN, the constant that is not equal
    /// to itself.
    fn may_be_nan(&mut self, v: &Value) -> bool {
        match v.state {
            InstanceState::Double(_) => true,
            InstanceState::Generic { unknown: true, .. } => self.may_be(v, self.core.double),
            _ => false,
        }
    }

    /// Whether `v`, a value that is not known whose type is no subtype of `t`, may
    /// be of a narrower type that is.
    fn may_be(&mut self, v: &Value, t: TypeId) -> bool {
        self.meet(v.ty, t, v.of_sdk)
    }

    /// Whether a constant may be of both types; `of_sdk`, one that the SDK made.
    fn meet(&mut self, of: TypeId, to: TypeId, of_sdk: bool) -> bool {
        let null = self.core.null;
        if self.sub(null, of) && self.sub(null, to) {
            return true;
        }
        let of = crate::ops::non_nullable(of, self.table);
        let to = crate::ops::non_nullable(to, self.table);
        let never = self.core.never;
        if self.sub(of, never) || self.sub(to, never) {
            return false;
        }
        if self.sub(of, to) || self.sub(to, of) {
            return true;
        }
        // A number of the web may be both an `int` and a `double`.
        let num = self.core.num;
        if self.table.web_target && self.sub(of, num) && self.sub(to, num) {
            return true;
        }
        match (self.table.get(of).clone(), self.table.get(to).clone()) {
            (Type::FutureOr { arg, .. }, _) => !self.closed(to) || self.meet(arg, to, of_sdk),
            (_, Type::FutureOr { arg, .. }) => !self.closed(of) || self.meet(of, arg, of_sdk),
            (
                Type::Record {
                    positional: a,
                    named: m,
                    ..
                },
                Type::Record {
                    positional: b,
                    named: n,
                    ..
                },
            ) => {
                a.len() == b.len()
                    && m.len() == n.len()
                    && m.iter().zip(n.iter()).all(|((x, _), (y, _))| x == y)
                    && (a.iter().zip(b.iter())).all(|(&x, &y)| self.meet(x, y, of_sdk))
                    && (m.iter().zip(n.iter())).all(|((_, x), (_, y))| self.meet(*x, *y, of_sdk))
            }
            (Type::Function { .. }, Type::Function { .. }) => true,
            (Type::Interface { class: a, .. }, Type::Interface { class: b, .. }) => {
                let subclass = |id: ClassId, c: ClassId| {
                    c == id
                        || (self.outline.hierarchy.get(id))
                            .is_some_and(|d| d.supertypes.contains_key(&c))
                };
                if self.primitive_class(a) || self.primitive_class(b) {
                    return false;
                }
                // The values of an enum are of its class, with any type arguments.
                let is_enum = |c: ClassId| self.program.class(c).kind == ClassKind::Enum;
                if is_enum(a) || is_enum(b) {
                    return subclass(a, b) || subclass(b, a);
                }
                // A class of both: of the SDK, if the value is, or any that a part of the
                // program not seen from here may have.
                !of_sdk
                    || self.program.classes.iter().enumerate().any(|(i, class)| {
                        let id = ClassId(i as u32);
                        self.program.library(class.library).is_sdk
                            && subclass(id, a)
                            && subclass(id, b)
                    })
            }
            // A record and a function are of no class but those that the types say.
            (
                Type::Record { .. } | Type::Function { .. } | Type::Interface { .. },
                Type::Record { .. } | Type::Function { .. } | Type::Interface { .. },
            ) => false,
            _ => true,
        }
    }

    /// Whether no value of `t`, without the null, can be a `Future`.
    fn closed(&self, t: TypeId) -> bool {
        match self.table.get(t) {
            Type::Record { .. } | Type::Function { .. } => true,
            Type::Interface { class, .. } => self.primitive_class(*class),
            _ => false,
        }
    }

    /// Whether nothing of a program can implement the class `c`.
    fn primitive_class(&self, c: ClassId) -> bool {
        let core = self.core;
        let classes = [
            core.bool_class,
            core.int_class,
            core.double_class,
            core.num_class,
            core.string_class,
        ];
        classes.contains(&Some(c))
    }

    /// [`Engine::matches_type`] for the value `v` of `e`, an element of a
    /// constant collection of `t`. In a compilation the static type of `e` was
    /// already checked with every other literal (`verify_elements`), as in the
    /// CFE, and an error there is the only one.
    pub fn element_matches_type(&mut self, u: UnitId, e: ExprId, v: &Value, t: TypeId) -> bool {
        self.matches_type(v, t)
            || self.table.for_compile
                && !matches!(
                    self.table.get(t),
                    Type::Function { .. } | Type::FutureOr { .. }
                )
                && !self.assignable(self.the_static(u, e), t)
    }

    /// On the web an integral constant is both an `int` and a `double`
    /// (`1.0 is int`): the type of the two that `v.ty` is not.
    fn other_js_number(&self, v: &Value) -> Option<TypeId> {
        if !self.table.web_target {
            return None;
        }
        match v.state {
            InstanceState::Int(_) => Some(self.core.double),
            InstanceState::Double(d) if d.is_none_or(|d| d.is_finite() && d.fract() == 0.0) => {
                Some(self.core.int)
            }
            _ => None,
        }
    }

    /// `isAssignableTo` of the static type.
    pub fn assignable(&mut self, a: TypeId, b: TypeId) -> bool {
        a == self.core.dynamic_ || self.sub(a, b)
    }

    fn value(&mut self, typ: TypeId, state: InstanceState) -> Value {
        let typ = self.erase(typ);
        Value::new(typ, state)
    }

    pub fn unknown(&mut self, typ: TypeId) -> Value {
        let typ = self.erase(typ);
        let element = match self.table.get(typ) {
            Type::Interface { class, args, .. }
                if Some(*class) == self.core.list_class && args.len() == 1 =>
            {
                Some(args[0])
            }
            _ => None,
        };
        Value::unknown(self.table, self.core, typ, element)
    }

    fn interface(&mut self, class: Option<ClassId>, args: Vec<TypeId>) -> TypeId {
        match class {
            Some(class) => self.table.intern(Type::Interface {
                class,
                args: args.into_boxed_slice(),
                nullable: false,
            }),
            None => self.core.dynamic_,
        }
    }

    // -- Errors --------------------------------------------------------------

    pub fn error(&self, u: UnitId, span: Span, code: Code) -> Invalid {
        Invalid {
            code,
            unit: u,
            span,
            args: Vec::new(),
            avoid_report: false,
            unresolved: false,
            exception: false,
            at_the_node: false,
            context: Vec::new(),
        }
    }

    /// `ConstructorElement.displayName`: `C` or `C.the_name`.
    fn constructor_display(&self, f: FunctionElementId) -> String {
        let fe = self.program.function(f);
        let cls = fe
            .class
            .map(|k| {
                self.interner
                    .resolve(self.program.class(k).name)
                    .to_string()
            })
            .unwrap_or_default();
        let the_name = self.interner.resolve(fe.name);
        if the_name.is_empty() || the_name == "new" {
            cls
        } else {
            format!("{cls}.{the_name}")
        }
    }

    /// `_constructor.source`: the unit of the constructor's declaration (that of
    /// the class, for the synthetic one).
    fn constructor_unit(&self, f: FunctionElementId) -> Option<UnitId> {
        let fe = self.program.function(f);
        match fe.node {
            FunctionRef::Function { unit, .. } | FunctionRef::Constructor { unit, .. } => {
                Some(unit)
            }
            FunctionRef::None => fe
                .class
                .and_then(|k| self.program.class(k).decl)
                .map(|d| d.unit),
        }
    }

    /// `_checkInitializers`: the error (not a runtime one) in the initializer
    /// moves to the creation node; without a context yet, it gets the one where
    /// it occurs.
    fn error_in_initializer(
        &self,
        i: &Invalid,
        f: Option<FunctionElementId>,
        where_: &str,
        error: ErrorAt,
    ) -> Invalid {
        let mut n = i.clone();
        if n.at_the_node {
            return n;
        }
        if n.context.is_empty()
            && let Some(f) = f
            && let Some(u) = self.constructor_unit(f)
        {
            let text = format!(
                "The error is in the {where_} of '{}', and occurs here.",
                self.constructor_display(f)
            );
            n.context.push((u, i.span, text));
        }
        n.unit = error.unit;
        n.span = error.span;
        n
    }

    /// `_stackTraceContextMessage`: at the name of the calling constructor (none
    /// for the synthetic one, whose `nameOffset` is -1).
    fn constructor_stack(
        &self,
        super_: FunctionElementId,
        f: FunctionElementId,
    ) -> Option<(UnitId, Span, String)> {
        if !matches!(
            self.program.function(f).node,
            FunctionRef::Constructor { .. }
        ) {
            return None;
        }
        let (u, span) = self.program.non_synthetic_function_name(f)?;
        let who = self.constructor_display(f);
        let text = format!(
            "The evaluated constructor '{}' is called by '{who}' and '{who}' is defined here.",
            self.constructor_display(super_)
        );
        Some((u, span, text))
    }

    fn inv(&self, u: UnitId, e: ExprId, code: Code) -> R {
        Constant::Invalid(Box::new(self.error(u, self.span(u, e), code)))
    }

    /// `InvalidConstant.genericError`.
    fn generic(&self, u: UnitId, e: ExprId, unresolved: bool) -> R {
        let code = if self.creation_args.contains(&(u, e)) {
            c::CONST_WITH_NON_CONSTANT_ARGUMENT
        } else {
            c::INVALID_CONSTANT
        };
        let mut i = self.error(u, self.span(u, e), code);
        i.unresolved = unresolved;
        Constant::Invalid(Box::new(i))
    }

    fn exception(&self, u: UnitId, e: ExprId, x: Exception) -> R {
        let mut i = self.error(u, self.span(u, e), x.code);
        i.exception = x.runtime;
        Constant::Invalid(Box::new(i))
    }

    // -- Expressions -----------------------------------------------------------

    /// `evaluateConstant`: `in_const` says whether the node is in a constant
    /// context (`inConstantContext`).
    pub fn evaluate(&mut self, cx: &Ctx, e: ExprId, in_const: bool) -> R {
        let r = self.evaluate_unconverted(cx, e, in_const);
        let r = self.torn_off_call(cx.unit, e, r);
        self.instantiate_reference(cx, e, r)
    }

    /// [`Self::evaluate`] of `e` alone, without what its context makes of it: `object.call`,
    /// or an instantiation. In running code those are not a part of the constant.
    pub(super) fn evaluate_unconverted(&mut self, cx: &Ctx, e: ExprId, in_const: bool) -> R {
        if self.replay.is_some() {
            return self.replayed(cx, e, in_const);
        }
        self.evaluate_node(cx, e, in_const)
    }

    /// [`Self::evaluate_unconverted`], without a look at the cycles of a replay.
    pub(super) fn evaluate_node(&mut self, cx: &Ctx, e: ExprId, in_const: bool) -> R {
        let before = self.unread;
        let mut r = self.evaluate_at(cx, e, in_const);
        if let Constant::Value(v) = &mut r
            && v.state.unknown()
        {
            self.unknown_values += 1;
            if !self.table.for_compile {
                v.unread |= self.unread != before;
                self.unread += usize::from(v.unread);
            }
        }
        r
    }

    /// Where a function is expected, the front end puts `object.call` in the place of an
    /// object with a method `call`, and no constant reads that property.
    fn torn_off_call(&self, u: UnitId, e: ExprId, r: R) -> R {
        let units = &self.body.units;
        match &r {
            Constant::Value(object)
                if self.table.for_compile
                    && (units.get(u.0 as usize)).is_some_and(|b| b.implicit_calls.contains(&e)) =>
            {
                let mut i = self.error(u, self.span(u, e), c::CONST_EVAL_PROPERTY_ACCESS);
                i.args = vec!["call".to_string(), self.format(object.ty)];
                i.exception = true;
                Constant::Invalid(Box::new(i))
            }
            _ => r,
        }
    }

    /// `visitFunctionReference` without written arguments (3.6.2
    /// `evaluation.dart:852-882`): the implicit instantiation of any expression
    /// (`tearoff_instantiation`). An inferred argument that mentions a type
    /// parameter is `CONST_WITH_TYPE_PARAMETERS_FUNCTION_TEAROFF`; otherwise
    /// `_instantiateFunctionType` (`:1939-1959`): the value whose function is
    /// generic (the type **of the element**) gets that type instantiated by the
    /// arguments and then substituted by the constructor's environment.
    fn instantiate_reference(&mut self, cx: &Ctx, e: ExprId, r: R) -> R {
        let Constant::Value(mut val) = r else {
            return r;
        };
        let u = cx.unit;
        // A constructor tear-off is a `ConstructorReference`
        // (`visitConstructorReference`), not a `FunctionReference`.
        if matches!(
            self.resolved(u, e),
            Some(Resolved::Constructor(_) | Resolved::ForwardedConstructor { .. })
        ) {
            return Constant::Value(val);
        }
        let Some(args) = self
            .body
            .units
            .get(u.0 as usize)
            .and_then(|b| b.tearoff_instantiation(e))
            .map(|a| a.to_vec())
        else {
            return Constant::Value(val);
        };
        if let Some(error) = self.instantiation_with_parameter(cx, e) {
            return error;
        }
        let InstanceState::Function {
            element: Function::Element(f) | Function::Forwarded { constructor: f, .. },
            alias,
            ..
        } = val.state
        else {
            return Constant::Value(val);
        };
        // The signature of a constructor has no type parameters: its tear-off
        // has those of the class, or of the type alias it goes through.
        let constructor = matches!(
            self.program.function(f).kind,
            FunctionKind::Constructor | FunctionKind::SyntheticConstructor
        );
        let sig = if constructor {
            val.ty
        } else {
            let Some(d) = self.outline.functions.get(f.0 as usize) else {
                return Constant::Value(val);
            };
            d.signature
        };
        let Type::Function {
            type_params,
            ret,
            positional,
            optional,
            named,
            nullable,
        } = self.table.get(sig).clone()
        else {
            return Constant::Value(val);
        };
        if type_params.is_empty() || args.is_empty() || type_params.len() != args.len() {
            return Constant::Value(val);
        }
        let without = self.table.intern(Type::Function {
            type_params: Box::new([]),
            ret,
            positional,
            optional,
            named,
            nullable,
        });
        let m: HashMap<TypeParamId, TypeId> = type_params
            .iter()
            .copied()
            .zip(args.iter().copied())
            .collect();
        let t = crate::ops::substitute(without, &m, self.table);
        val.ty = match &cx.types {
            Some(m) => crate::ops::substitute(t, m, self.table),
            None => t,
        };
        if let InstanceState::Function { element, .. } = val.state {
            val.state = InstanceState::Function {
                element,
                args: self.instantiation(cx, &args),
                alias,
            };
        }
        Constant::Value(val)
    }

    /// The type arguments `args` of a function value, as types of the run time.
    fn instantiation(&mut self, cx: &Ctx, args: &[TypeId]) -> Option<Rc<[TypeId]>> {
        if args.is_empty() {
            return None;
        }
        let args = args.iter().map(|&t| {
            let t = match &cx.types {
                Some(m) => crate::ops::substitute(t, m, self.table),
                None => t,
            };
            self.erase(t)
        });
        Some(args.collect())
    }

    /// The value of the constructor tear-off `e` (`visitConstructorReference`):
    /// `C.new`, `C<int>.new`, or through a type alias.
    fn constructor_reference(&mut self, cx: &Ctx, e: ExprId, element: Function) -> R {
        let t = self.the_static(cx.unit, e);
        let (mut args, mut alias) = (None, None);
        if let Type::Function {
            type_params, ret, ..
        } = self.table.get(t).clone()
        {
            if !type_params.is_empty() {
                alias = self.alias_that_changes_the_class(cx.unit, e);
            } else if let Type::Interface { args: a, .. } | Type::ExtensionType { args: a, .. } =
                self.table.get(ret).clone()
            {
                if let Some(error) = self.variable_left(cx, e, &a) {
                    return error;
                }
                args = self.instantiation(cx, &a);
            }
        }
        Constant::Value(self.value(
            t,
            InstanceState::Function {
                element,
                args,
                alias,
            },
        ))
    }

    /// The type alias that the tear-off `e` goes through, unless it is only
    /// another name of the class (`isProperRename`): the same number of type
    /// parameters with the same bounds, passed on in order.
    fn alias_that_changes_the_class(&mut self, u: UnitId, e: ExprId) -> Option<TypedefId> {
        let ExprKind::Property { target, .. } = &self.ast(u).expr(e).kind else {
            return None;
        };
        let Some(&Resolved::Element(Element::Typedef(td))) = self.resolved(u, *target) else {
            return None;
        };
        let data = &self.outline.typedefs[td.0 as usize];
        let (Type::Interface { class, args, .. }
        | Type::ExtensionType {
            decl: class, args, ..
        }) = self.table.get(data.target_type).clone()
        else {
            return Some(td);
        };
        let of_class = &self.outline.classes[class.0 as usize].type_params;
        if of_class.len() != data.type_params.len() {
            return Some(td);
        }
        let map: HashMap<TypeParamId, TypeId> =
            of_class.iter().copied().zip(args.iter().copied()).collect();
        let rename = (data.type_params.iter().zip(of_class)).zip(args.iter());
        let rename = rename.into_iter().all(|((&p, &q), &a)| {
            let passed = matches!(
                self.table.get(a),
                Type::TypeParameter { param, nullable: false } if *param == p
            );
            let (bound, of_class) = (self.table.param(p).bound, self.table.param(q).bound);
            let of_class = crate::ops::substitute(of_class, &map, self.table);
            passed && self.sub(bound, of_class) && self.sub(of_class, bound)
        });
        (!rename).then_some(td)
    }

    fn evaluate_at(&mut self, cx: &Ctx, e: ExprId, in_const: bool) -> R {
        let u = cx.unit;
        let a = self.ast(u);
        match &a.expr(e).kind {
            ExprKind::Int(span) => {
                let t = &self.program.unit(u).source[span.start..span.end];
                if self.the_static(u, e) == self.core.double {
                    let d = crate::inference::integer_as_double(t);
                    Constant::Value(Value::new(self.core.double, InstanceState::Double(d)))
                } else if (self.body.units.get(u.0 as usize)).and_then(|b| b.get_type(e))
                    == Some(self.core.dynamic_)
                {
                    // The literal is already an error (`inference::integers`).
                    let mut i = self.error(u, self.span(u, e), c::INVALID_CONSTANT);
                    i.avoid_report = true;
                    i.unresolved = true;
                    Constant::Invalid(Box::new(i))
                } else {
                    Constant::Value(self.number(self.integer(t)))
                }
            }
            ExprKind::Double(span) => {
                let t = &self.program.unit(u).source[span.start..span.end];
                Constant::Value(Value::new(
                    self.core.double,
                    InstanceState::Double(crate::constant::real_literal(t)),
                ))
            }
            ExprKind::Bool(b) => Constant::Value(Value::bool_(self.core, Some(*b))),
            ExprKind::Null => Constant::Value(Value::null(self.core)),
            ExprKind::String(lit) => self.string(cx, e, lit, in_const),
            ExprKind::Symbol(parts) => Constant::Value(Value::new(
                self.core.symbol,
                InstanceState::Symbol(Some(SymbolValue::literal(
                    parts,
                    self.interner,
                    self.program.unit(u).library,
                ))),
            )),
            ExprKind::Identifier(n) => {
                if let Some(v) = cx.lexical.as_ref().and_then(|l| l.get(&n.sym)) {
                    return Constant::Value(v.clone());
                }
                self.constant_value(cx, e, e, true)
            }
            ExprKind::Parenthesized(x) => self.evaluate(cx, *x, in_const),
            ExprKind::List {
                const_,
                elements,
                type_args,
            } => {
                if !(*const_ || in_const) {
                    return self.inv(u, e, c::MISSING_CONST_IN_LIST_LITERAL);
                }
                if let Some(error) = self.written_variable(cx, e, type_args) {
                    return error;
                }
                let typ = self.the_static(u, e);
                let element = match self.table.get(typ) {
                    Type::Interface { args, .. } if args.len() == 1 => args[0],
                    _ => self.core.dynamic_,
                };
                let element = self.erase(element);
                let list_type = self.interface(self.core.list_class, vec![element]);
                let mut list = Vec::new();
                if let Some(i) = self.build_list(cx, &mut list, elements, true) {
                    return match i {
                        Ok(()) => Constant::Value(self.unknown(list_type)),
                        Err(i) => Constant::Invalid(i),
                    };
                }
                Constant::Value(self.value(
                    list_type,
                    InstanceState::List {
                        element,
                        elements: Rc::new(list),
                        unknown: false,
                    },
                ))
            }
            ExprKind::SetOrMap {
                const_,
                elements,
                type_args,
            } => {
                if (*const_ || in_const)
                    && let Some(error) = self.written_variable(cx, e, type_args)
                {
                    return error;
                }
                let typ = self.the_static(u, e);
                let (cls, args) = match self.table.get(typ) {
                    Type::Interface { class, args, .. } => (Some(*class), args.to_vec()),
                    _ => (None, Vec::new()),
                };
                let is_set = cls.is_some() && cls == self.core.set_class;
                let is_map = cls.is_some() && cls == self.core.map_class;
                if !is_set {
                    if !(*const_ || in_const) {
                        return self.inv(u, e, c::MISSING_CONST_IN_MAP_LITERAL);
                    }
                    let (k, v) = if args.len() >= 2 {
                        (args[0], args[1])
                    } else {
                        (self.core.dynamic_, self.core.dynamic_)
                    };
                    let map_type = self.interface(self.core.map_class, vec![k, v]);
                    let mut map = Vec::new();
                    return match self.build_map(
                        cx,
                        &mut map,
                        &mut KeyIndex::for_constants(self),
                        elements,
                    ) {
                        Some(Ok(())) => Constant::Value(self.unknown(map_type)),
                        Some(Err(mut i)) => {
                            if !is_map {
                                i.avoid_report = true;
                            }
                            Constant::Invalid(i)
                        }
                        None => Constant::Value(self.value(
                            map_type,
                            InstanceState::Map {
                                entries: Rc::new(map),
                                unknown: false,
                            },
                        )),
                    };
                }
                if !(*const_ || in_const) {
                    return self.inv(u, e, c::MISSING_CONST_IN_SET_LITERAL);
                }
                let el = args.first().copied().unwrap_or(self.core.dynamic_);
                let set_type = self.interface(self.core.set_class, vec![el]);
                let mut set = Vec::new();
                match self.build_set(cx, &mut set, &mut KeyIndex::for_constants(self), elements) {
                    Some(Ok(())) => Constant::Value(self.unknown(set_type)),
                    Some(Err(i)) => Constant::Invalid(i),
                    None => Constant::Value(self.value(
                        set_type,
                        InstanceState::Set {
                            elements: Rc::new(set),
                            unknown: false,
                        },
                    )),
                }
            }
            ExprKind::Record {
                const_,
                positional,
                named,
            } => {
                let const_child = *const_ || in_const;
                let mut pos = Vec::new();
                for &x in positional.iter() {
                    match self.evaluate(cx, x, const_child) {
                        Constant::Value(v) => pos.push(v),
                        i => return i,
                    }
                }
                let mut the_named = Vec::new();
                for (n, x) in named.iter() {
                    match self.evaluate(cx, *x, const_child) {
                        Constant::Value(v) => the_named.push((n.sym, v)),
                        i => return i,
                    }
                }
                Constant::Value(self.record(pos, the_named))
            }
            ExprKind::InstanceCreation {
                keyword,
                arguments,
                constructor,
                ty,
            } => {
                let const_ = match keyword {
                    Some(keyword) => *keyword == ast::CreationKeyword::Const,
                    None => in_const,
                };
                let name = self.program.written_constructor(u, *ty, *constructor);
                if !const_ {
                    let called = match self.resolved(u, e) {
                        Some(Resolved::Constructor(f)) => self.is_called(*f),
                        _ => (self.created_extension_primary(u, e, name.map(|n| n.sym)))
                            .is_some_and(|(_, const_)| const_),
                    };
                    if in_const || !called || !self.any_form(cx) {
                        return self.generic(u, e, false);
                    }
                }
                if let Some(error) = self.variable_in_creation(cx, e) {
                    return error;
                }
                let Some(Resolved::Constructor(f)) = self.resolved(u, e) else {
                    // The forwarded constructor of a mixin application.
                    if let Some((f, typ)) = self.forwarded_constructor(u, e, name.map(|n| n.sym)) {
                        let kw = self.creation_keyword(u, e, keyword.is_some());
                        let r = self.call_constructor(cx, e, (f, Some(typ)), arguments, kw, const_);
                        return self.format_constructor_error(u, e, r);
                    }
                    // `const E(0)` through the primary constructor of an extension
                    // type (without a function in the model): the representation.
                    return match self.created_extension_primary(u, e, name.map(|n| n.sym)) {
                        Some(primary) => {
                            let kw = self.creation_keyword(u, e, keyword.is_some());
                            self.extension_primary(cx, e, primary, arguments, kw, const_)
                        }
                        None => self.inv(u, e, c::INVALID_CONSTANT),
                    };
                };
                let kw = self.creation_keyword(u, e, keyword.is_some());
                let r = self.call_constructor(cx, e, (*f, None), arguments, kw, const_);
                self.format_constructor_error(u, e, r)
            }
            ExprKind::Call { target, arguments } => {
                if let Some(Resolved::Constructor(f)) = self.resolved(u, e) {
                    let explicit_const = matches!(
                        a.expr(*target).kind,
                        ExprKind::DotShorthand { const_: true, .. }
                    );
                    // A shorthand stores its explicit keyword on the target,
                    // unlike an ordinary InstanceCreation expression.
                    let const_ = in_const || explicit_const;
                    let f = *f;
                    if !const_ && !(self.any_form(cx) && self.is_called(f)) {
                        return self.generic(u, e, false);
                    }
                    if let Some(error) = self.variable_in_creation(cx, e) {
                        return error;
                    }
                    let keyword = self.creation_keyword(u, e, explicit_const);
                    let r = self.call_constructor(cx, e, (f, None), arguments, keyword, const_);
                    return self.format_constructor_error(u, e, r);
                }
                let tgt = *target;
                // `const a = E.k(1);` through the forwarded constructor of a
                // mixin application.
                let explicit_const = matches!(
                    a.expr(tgt).kind,
                    ExprKind::DotShorthand { const_: true, .. }
                );
                if (in_const || explicit_const)
                    && let Some((f, typ)) = self.forwarded_call(u, e, tgt)
                {
                    if !self.forwards_const(typ) {
                        return self.inv(u, e, c::CONST_WITH_NON_CONST);
                    }
                    if let Some(error) = self.variable_in_creation(cx, e) {
                        return error;
                    }
                    let keyword = self.creation_keyword(u, e, explicit_const);
                    let r = self.call_constructor(cx, e, (f, Some(typ)), arguments, keyword, true);
                    return self.format_constructor_error(u, e, r);
                }
                // The primary constructor of an extension type (`A(true)`,
                // `A.n(1)`), which the model does not keep as a function: the creation
                // is worth the representation (`_fieldMap[representation]`, 3.6.2
                // `evaluation.dart:2573-2578`), the evaluated argument.
                if let Some(primary) = self.called_extension_primary(u, tgt) {
                    let const_ = in_const || explicit_const;
                    if !const_ && !(self.any_form(cx) && primary.1) {
                        return self.generic(u, e, false);
                    }
                    if let Some(error) = self.variable_in_creation(cx, e) {
                        return error;
                    }
                    let keyword = self.creation_keyword(u, e, explicit_const);
                    return self.extension_primary(cx, e, primary, arguments, keyword, const_);
                }
                // `assert(…)` as an expression is a `FunctionExpressionInvocation`
                // (the generic `visitNode`), not a `MethodInvocation`.
                let is_method = matches!(
                    a.expr(tgt).kind,
                    ExprKind::Identifier(_) | ExprKind::Property { .. }
                ) && !a.assert_invocations.contains(&e);
                if !is_method {
                    return self.generic(u, e, false);
                }
                // `identical(a, b)` from `dart:core`.
                if arguments.args.len() == 2
                    && arguments.args.iter().all(|x| x.name.is_none())
                    && self.core_identical(u, tgt)
                {
                    let (x, y) = (arguments.args[0].value, arguments.args[1].value);
                    let l = match self.evaluate(cx, x, in_const) {
                        Constant::Value(v) => v,
                        i => return i,
                    };
                    let r = match self.evaluate(cx, y, in_const) {
                        Constant::Value(v) => v,
                        i => return i,
                    };
                    let b = self.identical(&l, &r);
                    return Constant::Value(Value::bool_(self.core, b));
                }
                if self.invalid_type(u, e) {
                    let mut i = self.error(u, self.span(u, e), c::INVALID_CONSTANT);
                    i.unresolved = true;
                    return Constant::Invalid(Box::new(i));
                }
                self.inv(u, e, c::CONST_EVAL_METHOD_INVOCATION)
            }
            ExprKind::Property { target, name, .. } => {
                self.property(cx, e, *target, *name, in_const)
            }
            ExprKind::TypeArguments { target, type_args } => {
                // Generic type literal or function instantiation.
                match self.evaluate(cx, *target, in_const) {
                    Constant::Value(v) => match v.state {
                        InstanceState::Type(_) => {
                            let t = self.instantiated_literal(cx, *target, type_args);
                            // A type that is known has no variable left.
                            if t.is_none()
                                && let Some(error) = self.written_variable(cx, e, type_args)
                            {
                                return error;
                            }
                            Constant::Value(Value::new(self.core.type_, InstanceState::Type(t)))
                        }
                        InstanceState::Function { element, alias, .. } => {
                            // `visitFunctionReference` (3.6.2 `evaluation.dart:884-896`):
                            // a written argument that names a type parameter outside
                            // the constructor's lexical environment (`_getConstantValue`
                            // gives `CONST_TYPE_PARAMETER`, with constructor tear-offs)
                            // is `CONST_WITH_TYPE_PARAMETERS_FUNCTION_TEAROFF`.
                            // A compiler looks at the types that are worth something.
                            if let Some(error) = self.written_variable(cx, e, type_args) {
                                return error;
                            }
                            let lib = self.program.unit(u).library;
                            if !self.table.for_compile
                                && self.program.library(lib).features.version()
                                    >= dartforge_frontend::features::LanguageVersion::new(2, 15)
                            {
                                for &ty in type_args.iter() {
                                    let Some(t) = self.recorded_type(u, ty) else {
                                        continue;
                                    };
                                    if let Type::TypeParameter { param, .. } = self.table.get(t)
                                        && !cx.types.as_ref().is_some_and(|m| m.contains_key(param))
                                    {
                                        let span = self.program.unit(u).ast.ty(ty).span;
                                        return Constant::Invalid(Box::new(self.error(
                                            u,
                                            span,
                                            c::CONST_WITH_TYPE_PARAMETERS_FUNCTION_TEAROFF,
                                        )));
                                    }
                                }
                            }
                            // `_instantiateFunctionType`: the instantiated type goes
                            // through the constructor's substitution.
                            let t = self.the_static(u, e);
                            let t = match &cx.types {
                                Some(m) => crate::ops::substitute(t, m, self.table),
                                None => t,
                            };
                            let args: Vec<TypeId> = (type_args.iter())
                                .map(|ty| self.recorded_type(u, *ty).unwrap_or(self.core.dynamic_))
                                .collect();
                            let args = self.instantiation(cx, &args);
                            Constant::Value(self.value(
                                t,
                                InstanceState::Function {
                                    element,
                                    args,
                                    alias,
                                },
                            ))
                        }
                        _ => self.inv(u, e, c::INVALID_CONSTANT),
                    },
                    i => i,
                }
            }
            ExprKind::Unary { op, operand } => self.unary(cx, e, *op, *operand, in_const),
            ExprKind::Binary { op, left, right } => {
                self.binary(cx, e, *op, *left, *right, in_const)
            }
            ExprKind::Conditional {
                condition,
                then,
                else_,
            } => {
                let cond = match self.evaluate(cx, *condition, in_const) {
                    Constant::Value(v) => self.expected(v, self.core.bool_),
                    i => return i,
                };
                if !cond.state.is_bool() {
                    return self.inv(u, *condition, c::CONST_EVAL_TYPE_BOOL);
                }
                match cond.as_bool() {
                    Some(true) => {
                        if let Some(i) = self.not_potentially_constant(cx, *else_, in_const) {
                            return i;
                        }
                        self.evaluate(cx, *then, in_const)
                    }
                    Some(false) => {
                        if let Some(i) = self.not_potentially_constant(cx, *then, in_const) {
                            return i;
                        }
                        self.evaluate(cx, *else_, in_const)
                    }
                    None => {
                        let then = match self.evaluate_perhaps(cx, *then, in_const) {
                            Ok(v) => v,
                            Err(i) => return Constant::Invalid(i),
                        };
                        let else_ = match self.evaluate_perhaps(cx, *else_, in_const) {
                            Ok(v) => v,
                            Err(i) => return Constant::Invalid(i),
                        };
                        match (then, else_) {
                            (Constant::Value(_), Constant::Value(_)) => {
                                let t = self.the_static(u, e);
                                Constant::Value(self.unknown(t))
                            }
                            // The branch that fails is not the one that is evaluated.
                            (Constant::Invalid(_), v @ Constant::Value(_)) => v,
                            (then, _) => then,
                        }
                    }
                }
            }
            ExprKind::Is { value, ty, negated } => {
                let (ty, negated) = (*ty, *negated);
                let v = match self.evaluate(cx, *value, in_const) {
                    Constant::Value(v) => v,
                    i => return i,
                };
                // `visitIsExpression` (3.6.2 `evaluation.dart`): `runtimeTypeMatch`
                // of the value against the written type with the constructor's
                // lexical environment applied (`x is List<T>` in `C<int>`). The
                // condition of `l is String ? l.length : d` then picks a branch
                // and the other is not evaluated.
                let tgt = self.written_type(u, ty, e);
                let tgt = match &cx.types {
                    Some(m) => crate::ops::substitute(tgt, m, self.table),
                    None => tgt,
                };
                if let Some(error) = self.parameter_as_tested(cx, ty) {
                    return error;
                }
                if let Some(error) = self.variable_left(cx, e, &[tgt]) {
                    return error;
                }
                // A type that still mentions a type parameter: the result is
                // unknown (never proves an error).
                if self.mentions_parameter(tgt) {
                    return Constant::Value(Value::bool_(self.core, None));
                }
                let matches = self.type_match(&v, tgt);
                Constant::Value(Value::bool_(self.core, matches.map(|m| m != negated)))
            }
            ExprKind::As { value, ty } => {
                let ty = *ty;
                let v = match self.evaluate(cx, *value, in_const) {
                    Constant::Value(v) => v,
                    i => return i,
                };
                // `node.type.type` (`visitAsExpression`): the written type, not the
                // static type of the `as` (which the implicit instantiation changes).
                let tgt = self.written_type(u, ty, e);
                // The type of the `as` with the constructor's lexical environment
                // applied (`_substitution`, `x as List<T>` in `C<int>`): only what
                // still mentions a type parameter is left unchecked.
                let tgt = match &cx.types {
                    Some(m) => crate::ops::substitute(tgt, m, self.table),
                    None => tgt,
                };
                if let Some(error) = self.parameter_as_tested(cx, ty) {
                    return error;
                }
                if let Some(error) = self.variable_left(cx, e, &[tgt]) {
                    return error;
                }
                if tgt == self.core.dynamic_ || self.mentions_parameter(tgt) {
                    // Outside a constant expression the type variable has a value,
                    // and the cast to it may fail. An unknown value is not enough:
                    // of `(null as T) == null` it would be known.
                    if self.conservative_string_interpolation
                        && !in_const
                        && tgt != self.core.dynamic_
                    {
                        return self.inv(u, e, c::CONST_EVAL_THROWS_EXCEPTION);
                    }
                    return Constant::Value(v);
                }
                if !self.matches_type(&v, tgt) {
                    return self.inv(u, e, c::CONST_EVAL_THROWS_EXCEPTION);
                }
                Constant::Value(self.expected(v, tgt))
            }
            ExprKind::DotShorthand { .. } => {
                if let Some(k) = self.extension_primary_tearoff(u, e) {
                    return self.constructor_reference(cx, e, Function::Primary(k));
                }
                if self.denoted(u, e).is_some() {
                    return self.constant_value(cx, e, e, true);
                }
                let unresolved = self.resolved(u, e).is_none();
                self.generic(u, e, unresolved)
            }
            _ => self.generic(u, e, false),
        }
    }

    /// For the analyzer: the error of the type `ty` of an `is` or an `as`, when it is a type
    /// parameter that has no value, `T` or `T?`. Inside another type it is not looked at
    /// (`visitNamedType`, 3.6.2 `evaluation.dart:1066-1091, 1843-1860`).
    fn parameter_as_tested(&self, cx: &Ctx, ty: ast::TypeId) -> Option<R> {
        if self.table.for_compile {
            return None;
        }
        let t = self.recorded_type(cx.unit, ty)?;
        let Type::TypeParameter { param, .. } = self.table.get(t) else {
            return None;
        };
        let known = (cx.types.as_ref()).is_some_and(|types| types.contains_key(param));
        if known || self.table.decoration(t).is_some() {
            return None;
        }
        let span = self.ast(cx.unit).ty(ty).span;
        let error = self.error(cx.unit, span, c::CONST_TYPE_PARAMETER);
        Some(Constant::Invalid(Box::new(error)))
    }

    /// The resolved type of the annotation `ty` written in `u` (the static type
    /// of `e` when it was not recorded).
    fn written_type(&mut self, u: UnitId, ty: ast::TypeId, e: ExprId) -> TypeId {
        self.recorded_type(u, ty)
            .unwrap_or_else(|| self.the_static(u, e))
    }

    pub(crate) fn mentions_parameter(&self, t: TypeId) -> bool {
        match self.table.get(t) {
            Type::TypeParameter { .. } | Type::Intersection { .. } => true,
            Type::Interface { args, .. } | Type::ExtensionType { args, .. } => {
                args.iter().any(|a| self.mentions_parameter(*a))
            }
            Type::FutureOr { arg, .. } => self.mentions_parameter(*arg),
            Type::Function {
                ret,
                positional,
                optional,
                named,
                ..
            } => {
                self.mentions_parameter(*ret)
                    || positional
                        .iter()
                        .chain(optional.iter())
                        .any(|a| self.mentions_parameter(*a))
                    || named.iter().any(|(_, a, _)| self.mentions_parameter(*a))
            }
            Type::Record {
                positional, named, ..
            } => {
                positional.iter().any(|a| self.mentions_parameter(*a))
                    || named.iter().any(|(_, a)| self.mentions_parameter(*a))
            }
            _ => false,
        }
    }

    /// The span of the `new`/`const` keyword of an explicit creation.
    fn creation_keyword(&self, u: UnitId, e: ExprId, has: bool) -> Option<Span> {
        if !has {
            return None;
        }
        let s = self.span(u, e);
        let source = &self.program.unit(u).source;
        let text = source.get(s.start..s.end)?;
        let n = text
            .find(|c: char| !c.is_ascii_alphabetic())
            .unwrap_or(text.len());
        Some(Span {
            start: s.start,
            end: s.start + n,
        })
    }

    /// `evaluateAndFormatErrorsInConstructorCall`: a runtime exception becomes
    /// `CONST_EVAL_THROWS_EXCEPTION` at the creation.
    pub fn format_constructor_error(&self, u: UnitId, e: ExprId, r: R) -> R {
        self.error_of_creation(u, self.span(u, e), r)
    }

    /// [`Engine::format_constructor_error`] of the creation at `span`.
    fn error_of_creation(&self, u: UnitId, span: Span, r: R) -> R {
        match r {
            Constant::Invalid(i) if i.exception => {
                let mut n = self.error(u, span, c::CONST_EVAL_THROWS_EXCEPTION);
                n.avoid_report = i.avoid_report;
                // The exception's context, in the library's file
                // (`library.source`), after those the error already had.
                let text = dartforge_diagnostics::Diagnostic::with_code(
                    i.code,
                    i.span,
                    i.args.iter().map(|s| s.as_str()),
                )
                .message;
                let defining = self
                    .program
                    .library(self.program.unit(u).library)
                    .units
                    .first()
                    .copied()
                    .unwrap_or(u);
                n.context = i.context.clone();
                n.context.push((
                    defining,
                    i.span,
                    format!("The exception is '{text}' and occurs here."),
                ));
                Constant::Invalid(Box::new(n))
            }
            r => r,
        }
    }

    // -- Strings ---------------------------------------------------------------

    fn string(&mut self, cx: &Ctx, e: ExprId, lit: &ast::StringLit, in_const: bool) -> R {
        let u = cx.unit;
        let mut acc: Vec<u16> = Vec::new();
        let mut unknown = false;
        for p in lit.parts.iter() {
            match p {
                ast::StringPart::Text(t) => acc.extend(t.code_units()),
                ast::StringPart::Interpolation(x) => {
                    let v = match self.evaluate(cx, *x, in_const) {
                        Constant::Value(v) => v,
                        i => return i,
                    };
                    if self.open(&v) {
                        unknown = true;
                        continue;
                    }
                    if !v.state.is_bool_num_string_or_null() {
                        let s = self.interpolation_span(u, *x);
                        return Constant::Invalid(Box::new(self.error(
                            u,
                            s,
                            c::CONST_EVAL_TYPE_BOOL_NUM_STRING,
                        )));
                    }
                    // The constructor of a constant runs in the program, where JavaScript
                    // writes some numbers in another way.
                    let by_constructor = !in_const
                        && (cx.lexical.is_some()
                            || (self.vars_stack.last())
                                .is_some_and(|&v| !self.program.variable(v).const_));
                    if by_constructor
                        && self.table.web_target
                        && matches!(v.state.js_number(), Some(Some(d))
                            if !super::value::js_writes_as_constant(d))
                    {
                        unknown = true;
                        continue;
                    }
                    if self.conservative_string_interpolation
                        && matches!(
                            v.state,
                            InstanceState::Double(_) | InstanceState::Null { invalid: true }
                        )
                    {
                        unknown = true;
                        continue;
                    }
                    match v
                        .state
                        .to_text(self.table.web_target, &|_| String::new(), &|_| {
                            String::new()
                        }) {
                        Ok(InstanceState::Str(Some(s))) => acc.extend(s.iter()),
                        Ok(_) => unknown = true,
                        Err(x) => return self.exception(u, e, x),
                    }
                }
            }
        }
        let st = if unknown { None } else { Some(acc.into()) };
        Constant::Value(Value::new(self.core.string, InstanceState::Str(st)))
    }

    /// The range of the `InterpolationExpression`: `$x` or `${e}`.
    fn interpolation_span(&self, u: UnitId, x: ExprId) -> Span {
        let s = self.span(u, x);
        let b = self.program.unit(u).source.as_bytes();
        if s.start >= 1 && b[s.start - 1] == b'$' {
            return Span {
                start: s.start - 1,
                end: s.end,
            };
        }
        let mut i = s.start;
        while i > 0 && b[i - 1].is_ascii_whitespace() {
            i -= 1;
        }
        if i >= 2 && &b[i - 2..i] == b"${" {
            let mut j = s.end;
            while j < b.len() && b[j].is_ascii_whitespace() {
                j += 1;
            }
            let end = if j < b.len() && b[j] == b'}' {
                j + 1
            } else {
                s.end
            };
            return Span { start: i - 2, end };
        }
        s
    }

    // -- Collections -------------------------------------------------------------

    /// `_buildListConstant`: `None` complete; `Some(Ok(()))` unknown (unknown
    /// `if` condition); `Some(Err)` error.
    fn build_list(
        &mut self,
        cx: &Ctx,
        list: &mut Vec<Value>,
        elems: &[CollectionElement],
        const_child: bool,
    ) -> Option<Result<(), Box<Invalid>>> {
        let u = cx.unit;
        // Some element is there or not, and which one is not known.
        let mut open = false;
        for el in elems {
            match el {
                CollectionElement::Expression(x) => match self.evaluate(cx, *x, const_child) {
                    Constant::Value(v) => list.push(v),
                    Constant::Invalid(i) => return Some(Err(i)),
                },
                CollectionElement::For { .. } | CollectionElement::ForIn { .. } => {
                    return Some(Err(Box::new(self.error(
                        u,
                        self.element_span(u, el),
                        c::CONST_EVAL_FOR_ELEMENT,
                    ))));
                }
                CollectionElement::If {
                    condition,
                    case_pattern,
                    then,
                    else_,
                    ..
                } => {
                    if case_pattern.is_some() {
                        return Some(Err(Box::new(self.error(
                            u,
                            self.element_span(u, el),
                            c::INVALID_CONSTANT,
                        ))));
                    }
                    let cond = match self.evaluate(cx, *condition, const_child) {
                        Constant::Value(v) => v,
                        Constant::Invalid(i) => return Some(Err(i)),
                    };
                    if cond.actually_unknown() {
                        return Some(Ok(()));
                    }
                    match cond.as_bool() {
                        None => {
                            return Some(Err(Box::new(self.error(
                                u,
                                self.span(u, *condition),
                                c::NON_BOOL_CONDITION,
                            ))));
                        }
                        Some(true) => {
                            match self.build_list(cx, list, std::slice::from_ref(then), const_child)
                            {
                                Some(Err(i)) => return Some(Err(i)),
                                Some(Ok(())) => open = true,
                                None => {}
                            }
                        }
                        Some(false) => {
                            if let Some(el) = else_ {
                                match self.build_list(
                                    cx,
                                    list,
                                    std::slice::from_ref(el),
                                    const_child,
                                ) {
                                    Some(Err(i)) => return Some(Err(i)),
                                    Some(Ok(())) => open = true,
                                    None => {}
                                }
                            }
                        }
                    }
                }
                CollectionElement::MapEntry { .. } => {
                    return Some(Err(Box::new(self.error(
                        u,
                        self.element_span(u, el),
                        c::MAP_ENTRY_NOT_IN_MAP,
                    ))));
                }
                CollectionElement::Spread { value, null_aware } => {
                    let v = match self.evaluate(cx, *value, const_child) {
                        Constant::Value(v) => v,
                        Constant::Invalid(i) => return Some(Err(i)),
                    };
                    if v.state.is_null() && *null_aware {
                        continue;
                    }
                    if v.state.unknown() {
                        open = true;
                        continue;
                    }
                    match v.as_list().or_else(|| v.as_set()) {
                        Some(xs) => list.extend(xs.iter().cloned()),
                        None => {
                            return Some(Err(Box::new(self.error(
                                u,
                                self.span(u, *value),
                                c::CONST_SPREAD_EXPECTED_LIST_OR_SET,
                            ))));
                        }
                    }
                }
                CollectionElement::NullAwareExpression(x) => {
                    let v = match self.evaluate(cx, *x, const_child) {
                        Constant::Value(v) => v,
                        Constant::Invalid(i) => return Some(Err(i)),
                    };
                    if v.state.is_null() {
                        continue;
                    }
                    if self.may_be_null(&v) {
                        open = true;
                        continue;
                    }
                    list.push(v);
                }
            }
        }
        open.then_some(Ok(()))
    }

    fn build_set(
        &mut self,
        cx: &Ctx,
        set: &mut Vec<Value>,
        index: &mut KeyIndex,
        elems: &[CollectionElement],
    ) -> Option<Result<(), Box<Invalid>>> {
        let u = cx.unit;
        // Some element is there or not, and which one is not known.
        let mut open = false;
        for el in elems {
            match el {
                CollectionElement::Expression(x) | CollectionElement::NullAwareExpression(x) => {
                    match self.evaluate(cx, *x, true) {
                        Constant::Value(v) => {
                            if matches!(el, CollectionElement::NullAwareExpression(_))
                                && v.state.is_null()
                            {
                                continue;
                            }
                            if matches!(el, CollectionElement::NullAwareExpression(_))
                                && self.may_be_null(&v)
                            {
                                open = true;
                                continue;
                            }
                            self.insert_into_set(set, index, v);
                        }
                        Constant::Invalid(i) => return Some(Err(i)),
                    }
                }
                CollectionElement::For { .. } | CollectionElement::ForIn { .. } => {
                    return Some(Err(Box::new(self.error(
                        u,
                        self.element_span(u, el),
                        c::CONST_EVAL_FOR_ELEMENT,
                    ))));
                }
                CollectionElement::If {
                    condition,
                    case_pattern,
                    then,
                    else_,
                    ..
                } => {
                    if case_pattern.is_some() {
                        return Some(Err(Box::new(self.error(
                            u,
                            self.element_span(u, el),
                            c::INVALID_CONSTANT,
                        ))));
                    }
                    let cond = match self.evaluate(cx, *condition, true) {
                        Constant::Value(v) => v,
                        Constant::Invalid(i) => return Some(Err(i)),
                    };
                    if cond.actually_unknown() {
                        return Some(Ok(()));
                    }
                    let branch = match cond.as_bool() {
                        None => {
                            return Some(Err(Box::new(self.error(
                                u,
                                self.span(u, *condition),
                                c::NON_BOOL_CONDITION,
                            ))));
                        }
                        Some(true) => Some(&**then),
                        Some(false) => else_.as_deref(),
                    };
                    if let Some(r) = branch {
                        match self.build_set(cx, set, index, std::slice::from_ref(r)) {
                            Some(Err(i)) => return Some(Err(i)),
                            Some(Ok(())) => open = true,
                            None => {}
                        }
                    }
                }
                CollectionElement::MapEntry { .. } => {
                    return Some(Err(Box::new(self.error(
                        u,
                        self.element_span(u, el),
                        c::MAP_ENTRY_NOT_IN_MAP,
                    ))));
                }
                CollectionElement::Spread { value, null_aware } => {
                    let v = match self.evaluate(cx, *value, true) {
                        Constant::Value(v) => v,
                        Constant::Invalid(i) => return Some(Err(i)),
                    };
                    if v.state.is_null() && *null_aware {
                        continue;
                    }
                    if v.state.unknown() {
                        open = true;
                        continue;
                    }
                    match v.as_set().or_else(|| v.as_list()) {
                        Some(xs) => {
                            for x in xs.iter() {
                                self.insert_into_set(set, index, x.clone());
                            }
                        }
                        None => {
                            return Some(Err(Box::new(self.error(
                                u,
                                self.span(u, *value),
                                c::CONST_SPREAD_EXPECTED_LIST_OR_SET,
                            ))));
                        }
                    }
                }
            }
        }
        open.then_some(Ok(()))
    }

    /// The position in `map` of the key equal to `k` ([`Engine::equal`]), through
    /// `index`: a primitive key by hash, any other by comparison with the
    /// other non-primitive keys only (a primitive is never equal to them).
    fn key_position(
        &mut self,
        index: &KeyIndex,
        map: &[(Value, Value)],
        k: &Value,
    ) -> Option<usize> {
        index.find(self, k, |p| &map[p].0)
    }

    fn insert_into_set(&mut self, set: &mut Vec<Value>, index: &mut KeyIndex, v: Value) {
        if index.find(self, &v, |p| &set[p]).is_none() {
            index.add(&v, set.len());
            set.push(v);
        }
    }

    fn build_map(
        &mut self,
        cx: &Ctx,
        map: &mut Vec<(Value, Value)>,
        index: &mut KeyIndex,
        elems: &[CollectionElement],
    ) -> Option<Result<(), Box<Invalid>>> {
        let u = cx.unit;
        // Some element is there or not, and which one is not known.
        let mut open = false;
        for el in elems {
            match el {
                CollectionElement::Expression(_) | CollectionElement::NullAwareExpression(_) => {
                    return Some(Err(Box::new(self.error(
                        u,
                        self.element_span(u, el),
                        c::EXPRESSION_IN_MAP,
                    ))));
                }
                CollectionElement::For { .. } | CollectionElement::ForIn { .. } => {
                    return Some(Err(Box::new(self.error(
                        u,
                        self.element_span(u, el),
                        c::CONST_EVAL_FOR_ELEMENT,
                    ))));
                }
                CollectionElement::If {
                    condition,
                    case_pattern,
                    then,
                    else_,
                    ..
                } => {
                    if case_pattern.is_some() {
                        return Some(Err(Box::new(self.error(
                            u,
                            self.element_span(u, el),
                            c::INVALID_CONSTANT,
                        ))));
                    }
                    let cond = match self.evaluate(cx, *condition, true) {
                        Constant::Value(v) => v,
                        Constant::Invalid(i) => return Some(Err(i)),
                    };
                    if cond.actually_unknown() {
                        return Some(Ok(()));
                    }
                    let branch = match cond.as_bool() {
                        None => {
                            return Some(Err(Box::new(self.error(
                                u,
                                self.span(u, *condition),
                                c::NON_BOOL_CONDITION,
                            ))));
                        }
                        Some(true) => Some(&**then),
                        Some(false) => else_.as_deref(),
                    };
                    if let Some(r) = branch {
                        match self.build_map(cx, map, index, std::slice::from_ref(r)) {
                            Some(Err(i)) => return Some(Err(i)),
                            Some(Ok(())) => open = true,
                            None => {}
                        }
                    }
                }
                CollectionElement::MapEntry {
                    key,
                    value,
                    null_aware_key,
                    null_aware_value,
                } => {
                    let k = self.evaluate(cx, *key, true);
                    let v = self.evaluate(cx, *value, true);
                    let k = match k {
                        Constant::Value(k) => k,
                        Constant::Invalid(i) => return Some(Err(i)),
                    };
                    let v = match v {
                        Constant::Value(v) => v,
                        Constant::Invalid(i) => return Some(Err(i)),
                    };
                    if (*null_aware_key && k.state.is_null())
                        || (*null_aware_value && v.state.is_null())
                    {
                        continue;
                    }
                    if (*null_aware_key && self.may_be_null(&k))
                        || (*null_aware_value && self.may_be_null(&v))
                    {
                        open = true;
                        continue;
                    }
                    match self.key_position(index, map, &k) {
                        Some(p) => map[p].1 = v,
                        None => {
                            index.add(&k, map.len());
                            map.push((k, v));
                        }
                    }
                }
                CollectionElement::Spread { value, null_aware } => {
                    let v = match self.evaluate(cx, *value, true) {
                        Constant::Value(v) => v,
                        Constant::Invalid(i) => return Some(Err(i)),
                    };
                    if v.state.is_null() && *null_aware {
                        continue;
                    }
                    if v.state.unknown() {
                        open = true;
                        continue;
                    }
                    match v.as_map() {
                        Some(xs) => {
                            for (k, x) in xs.iter() {
                                match self.key_position(index, map, k) {
                                    Some(p) => map[p].1 = x.clone(),
                                    None => {
                                        index.add(k, map.len());
                                        map.push((k.clone(), x.clone()));
                                    }
                                }
                            }
                        }
                        None => {
                            return Some(Err(Box::new(self.error(
                                u,
                                self.span(u, *value),
                                c::CONST_SPREAD_EXPECTED_MAP,
                            ))));
                        }
                    }
                }
            }
        }
        open.then_some(Ok(()))
    }

    /// The range of a collection element.
    pub fn element_span(&self, u: UnitId, el: &CollectionElement) -> Span {
        let a = self.ast(u);
        let source = self.program.unit(u).source.as_bytes();
        match el {
            CollectionElement::Expression(x) => a.expr(*x).span,
            CollectionElement::NullAwareExpression(x) => {
                let s = a.expr(*x).span;
                Span {
                    start: back_up_to(source, s.start, b'?'),
                    end: s.end,
                }
            }
            CollectionElement::MapEntry { key, value, .. } => {
                let (k, v) = (a.expr(*key).span, a.expr(*value).span);
                Span {
                    start: back_up_to(source, k.start, b'?'),
                    end: v.end,
                }
            }
            CollectionElement::Spread { value, .. } => {
                let s = a.expr(*value).span;
                Span {
                    start: back_up_word(source, s.start, &["...?", "..."]),
                    end: s.end,
                }
            }
            CollectionElement::If {
                condition,
                then,
                else_,
                ..
            } => {
                let s = a.expr(*condition).span;
                let end = else_
                    .as_ref()
                    .map(|x| self.element_span(u, x))
                    .unwrap_or_else(|| self.element_span(u, then))
                    .end;
                Span {
                    start: back_up_word(source, s.start, &["if"]),
                    end,
                }
            }
            CollectionElement::For {
                body,
                init,
                condition,
                updates,
                ..
            } => {
                let end = self.element_span(u, body).end;
                let first = condition
                    .map(|x| a.expr(x).span.start)
                    .or_else(|| updates.first().map(|x| a.expr(*x).span.start))
                    .unwrap_or(end);
                let _ = init;
                Span {
                    start: for_start(source, first),
                    end,
                }
            }
            CollectionElement::ForIn { body, iterable, .. } => {
                let end = self.element_span(u, body).end;
                Span {
                    start: for_start(source, a.expr(*iterable).span.start),
                    end,
                }
            }
        }
    }

    // -- Operadores ------------------------------------------------------------

    fn is_of_extension(&self, u: UnitId, e: ExprId) -> Option<Code> {
        match self.resolved(u, e)? {
            Resolved::ExtensionMember { .. } => Some(c::CONST_EVAL_EXTENSION_METHOD),
            Resolved::Member { class, .. }
                if self.program.class(*class).kind == ClassKind::ExtensionType =>
            {
                Some(c::CONST_EVAL_EXTENSION_TYPE_METHOD)
            }
            _ => None,
        }
    }

    fn unary(&mut self, cx: &Ctx, e: ExprId, op: UnaryOp, operand: ExprId, in_const: bool) -> R {
        let u = cx.unit;
        if let Some(code) = self.is_of_extension(u, e) {
            return self.inv(u, e, code);
        }
        // Postfix operators (`a++`, `a!`) have no visit of their own
        // (`visitNode`): the generic error at the node. `visitPrefixExpression`:
        // the operand first (its error wins); only then are `++`/`--` the
        // generic error.
        // `a!`: the analyzer refuses it. The CFE evaluates it before 3.14; from
        // 3.14 on it is an error at the `!` when it is reached, so a `const`
        // constructor may have it as long as no constant gets there.
        if op == UnaryOp::NullAssert && self.table.for_compile {
            let since_3_14 = dartforge_frontend::LanguageVersion::DART_3_14;
            if self.program.platform_since(since_3_14) {
                let end = self.span(u, e).end;
                let bang = Span {
                    start: end - 1,
                    end,
                };
                let mut i = self.error(u, bang, c::INVALID_CONSTANT);
                i.at_the_node = true;
                return Constant::Invalid(Box::new(i));
            }
            return match self.evaluate(cx, operand, in_const) {
                Constant::Value(v) if v.state.is_null() => {
                    self.inv(u, e, c::CONST_EVAL_THROWS_EXCEPTION)
                }
                Constant::Value(v) => {
                    let t = crate::ops::non_nullable(v.ty, self.table);
                    Constant::Value(self.expected(v, t))
                }
                r => r,
            };
        }
        if matches!(
            op,
            UnaryOp::PostfixInc | UnaryOp::PostfixDec | UnaryOp::NullAssert
        ) {
            return self.generic(u, e, false);
        }
        let v = match self.evaluate(cx, operand, in_const) {
            Constant::Value(v) => v,
            i => return i,
        };
        if !matches!(op, UnaryOp::Neg | UnaryOp::Not | UnaryOp::BitNot) {
            return self.generic(u, e, false);
        }
        if self.open(&v) {
            let t = self.the_static(u, e);
            return Constant::Value(self.unknown(t));
        }
        if self.table.web_target
            && let Some(s) = v.state.js_unary(op)
        {
            return Constant::Value(self.number(s));
        }
        let r = match op {
            UnaryOp::Not => v.state.logical_not().map(|s| (self.core.bool_, s)),
            UnaryOp::BitNot => v.state.negate_bits().map(|s| (self.core.int, s)),
            _ => v.state.negate().map(|s| {
                let t = if matches!(s, InstanceState::Double(_)) {
                    self.core.double
                } else {
                    self.core.int
                };
                (t, s)
            }),
        };
        match r {
            Ok((t, s)) => Constant::Value(Value::new(t, s)),
            Err(x) => self.exception(u, e, x),
        }
    }

    /// The value of `e`, which is evaluated only if a value that is not known says so.
    /// `Ok` of an error: `e` fails if it is evaluated, which for a compiler does not
    /// refuse the program. `Err`: `e` is no constant expression, evaluated or not.
    fn evaluate_perhaps(
        &mut self,
        cx: &Ctx,
        e: ExprId,
        in_const: bool,
    ) -> Result<Constant, Box<Invalid>> {
        let Some(r) = self.unless_circular(|m| m.evaluate(cx, e, in_const)) else {
            let mut i = self.error(
                cx.unit,
                self.span(cx.unit, e),
                c::RECURSIVE_COMPILE_TIME_CONSTANT,
            );
            i.avoid_report = true;
            return Ok(Constant::Invalid(Box::new(i)));
        };
        match r {
            Constant::Invalid(i) if !self.table.for_compile => Err(i),
            r @ Constant::Invalid(_) => match self.not_potentially_constant(cx, e, in_const) {
                Some(Constant::Invalid(i)) => Err(i),
                _ => Ok(r),
            },
            r => Ok(r),
        }
    }

    /// The value of the integer literal `text`, which is valid for the target.
    fn integer(&self, text: &str) -> InstanceState {
        let value = crate::constant::integer_literal(text);
        if !self.table.for_compile {
            return InstanceState::Int(value);
        }
        if self.table.web_target {
            // The number of JavaScript, positive too from `0x8000000000000000` on.
            return match value {
                Some(0..=0x20_0000_0000_0000) => InstanceState::Int(value),
                _ => crate::inference::integer_as_double(text)
                    .map_or(InstanceState::Int(None), super::value::js_int),
            };
        }
        // Only the `9223372036854775808` of `-9223372036854775808` is above 64 bits.
        InstanceState::Int(Some(value.unwrap_or(i64::MIN)))
    }

    /// The value of a state of [`super::value::js_operation`].
    fn number(&self, s: InstanceState) -> Value {
        let ty = if s.is_int() {
            self.core.int
        } else {
            self.core.double
        };
        Value::new(ty, s)
    }

    fn binary(
        &mut self,
        cx: &Ctx,
        e: ExprId,
        op: BinaryOp,
        left: ExprId,
        right: ExprId,
        in_const: bool,
    ) -> R {
        let u = cx.unit;
        if let Some(code) = self.is_of_extension(u, e) {
            return self.inv(u, e, code);
        }
        let l = match self.evaluate(cx, left, in_const) {
            Constant::Value(v) => v,
            i => return i,
        };
        match op {
            BinaryOp::And | BinaryOp::Or => {
                let l = self.expected(l, self.core.bool_);
                let short_circuit = if op == BinaryOp::And {
                    Some(false)
                } else {
                    Some(true)
                };
                if l.as_bool() == short_circuit
                    && let Some(i) = self.not_potentially_constant(cx, right, in_const)
                {
                    return i;
                }
                if self.table.for_compile && matches!(l.state, InstanceState::Bool(None)) {
                    // Without a value on the right, the left decided.
                    let value = match self.evaluate_perhaps(cx, right, in_const) {
                        Ok(Constant::Value(d)) => match self.expected(d, self.core.bool_).state {
                            InstanceState::Bool(d) => d.filter(|_| d == short_circuit),
                            _ => short_circuit,
                        },
                        Ok(Constant::Invalid(_)) => short_circuit,
                        Err(i) => return Constant::Invalid(i),
                    };
                    return Constant::Value(Value::bool_(self.core, value));
                }
                // `lazyAnd`/`lazyOr`.
                let mut at_the_node = None;
                let r = (|| -> Result<InstanceState, Exception> {
                    match &l.state {
                        InstanceState::Bool(v) => {
                            if *v == short_circuit {
                                return Ok(InstanceState::Bool(*v));
                            }
                            let d = match self.evaluate(cx, right, in_const) {
                                Constant::Value(d) => self.expected(d, self.core.bool_),
                                Constant::Invalid(i) => {
                                    let x = Exception::new(i.code);
                                    at_the_node = i.at_the_node.then_some(i);
                                    return Err(x);
                                }
                            };
                            if !d.state.is_bool() {
                                return Err(Exception::new(c::CONST_EVAL_TYPE_BOOL));
                            }
                            if v.is_none() {
                                return Ok(InstanceState::Bool(None));
                            }
                            d.state.to_bool()
                        }
                        _ => Err(Exception::new(c::CONST_EVAL_TYPE_BOOL)),
                    }
                })();
                if let Some(i) = at_the_node {
                    return Constant::Invalid(i);
                }
                return match r {
                    Ok(s) => Constant::Value(Value::new(self.core.bool_, s)),
                    Err(x) => self.exception(u, e, x),
                };
            }
            BinaryOp::IfNull => {
                if !l.state.is_null() {
                    if let Some(i) = self.not_potentially_constant(cx, right, in_const) {
                        return i;
                    }
                    if !self.table.for_compile || !self.may_be_null(&l) {
                        return Constant::Value(l);
                    }
                    // Without a value on the right, the left is not null.
                    return Constant::Value(match self.evaluate_perhaps(cx, right, in_const) {
                        Ok(Constant::Value(_)) => {
                            let t = self.the_static(u, e);
                            self.unknown(t)
                        }
                        Ok(Constant::Invalid(_)) => {
                            let t = crate::ops::non_nullable(l.ty, self.table);
                            self.expected(l, t)
                        }
                        Err(i) => return Constant::Invalid(i),
                    });
                }
                return self.evaluate(cx, right, in_const);
            }
            _ => {}
        }
        let r = match self.evaluate(cx, right, in_const) {
            Constant::Value(v) => v,
            i => return i,
        };
        if !matches!(op, BinaryOp::Eq | BinaryOp::NotEq) && (self.open(&l) || self.open(&r)) {
            let t = self.the_static(u, e);
            return Constant::Value(self.unknown(t));
        }
        match self.operation(cx.lib, op, &l, &r) {
            Some(Ok(v)) => Constant::Value(v),
            Some(Err(x)) => self.exception(u, e, x),
            None => self.generic(u, e, false),
        }
    }

    /// The result of `l op r`; `None` for what is no operator of two values.
    fn operation(
        &mut self,
        lib: LibraryId,
        op: BinaryOp,
        l: &Value,
        r: &Value,
    ) -> Option<Result<Value, Exception>> {
        if self.table.web_target
            && let Some(s) = super::value::js_operation(op, &l.state, &r.state)
        {
            return Some(s.map(|s| self.number(s)));
        }
        let res: Result<(TypeId, InstanceState), Exception> = match op {
            BinaryOp::BitAnd | BinaryOp::BitOr | BinaryOp::BitXor => {
                if l.state.is_bool() && r.state.is_bool() {
                    let s = match op {
                        BinaryOp::BitAnd => l.state.logical_and(&r.state),
                        BinaryOp::BitOr => l.state.logical_or(&r.state),
                        _ => l.state.logical_xor(&r.state),
                    };
                    s.map(|s| (self.core.bool_, s))
                } else if l.state.is_int() && r.state.is_int() {
                    let s = match op {
                        BinaryOp::BitAnd => l.state.bit_and(&r.state),
                        BinaryOp::BitOr => l.state.bit_or(&r.state),
                        _ => l.state.bit_xor(&r.state),
                    };
                    s.map(|s| (self.core.int, s))
                } else {
                    Err(Exception::new(c::CONST_EVAL_TYPE_BOOL_INT))
                }
            }
            BinaryOp::Eq | BinaryOp::NotEq => self.equal_equal(lib, l, r).map(|b| {
                let b = if op == BinaryOp::NotEq {
                    b.map(|x| !x)
                } else {
                    b
                };
                (self.core.bool_, InstanceState::Bool(b))
            }),
            BinaryOp::Gt => l
                .state
                .greater(&r.state, self.table.web_target)
                .map(|s| (self.core.bool_, s)),
            BinaryOp::GtEq => l
                .state
                .greater_or_equal(&r.state, self.table.web_target)
                .map(|s| (self.core.bool_, s)),
            BinaryOp::Lt => l
                .state
                .less(&r.state, self.table.web_target)
                .map(|s| (self.core.bool_, s)),
            BinaryOp::LtEq => l
                .state
                .less_or_equal(&r.state, self.table.web_target)
                .map(|s| (self.core.bool_, s)),
            BinaryOp::Shl => l
                .state
                .shift_left(&r.state, self.table.for_compile)
                .map(|s| (self.core.int, s)),
            BinaryOp::Shr => l
                .state
                .shift_right(&r.state, self.table.for_compile)
                .map(|s| (self.core.int, s)),
            BinaryOp::UShr => l
                .state
                .logical_shift_right(&r.state)
                .map(|s| (self.core.int, s)),
            BinaryOp::TruncDiv => l.state.integer_divide(&r.state).map(|s| (self.core.int, s)),
            BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Rem => {
                let s = match op {
                    BinaryOp::Add => l.state.add(&r.state),
                    BinaryOp::Sub => l.state.subtract(&r.state),
                    BinaryOp::Mul => l.state.multiply(&r.state),
                    BinaryOp::Div => l.state.divide(&r.state),
                    _ => l.state.rest(&r.state),
                };
                s.map(|s| {
                    let t = match s {
                        InstanceState::Int(_) => self.core.int,
                        InstanceState::Double(_) => self.core.double,
                        _ => self.core.string,
                    };
                    (t, s)
                })
            }
            _ => return None,
        };
        Some(res.map(|(t, s)| Value::new(t, s)))
    }

    /// `equalEqual`: with `patterns` on (3.0+), primitive or `double`.
    fn equal_equal(
        &mut self,
        lib: LibraryId,
        l: &Value,
        r: &Value,
    ) -> Result<Option<bool>, Exception> {
        let unknown = l.state.unknown() || r.state.unknown();
        if l.state.is_null() || r.state.is_null() {
            return Ok(if unknown {
                self.compare_unknown(l, r)
            } else {
                Some(l.state.is_null() && r.state.is_null())
            });
        }
        let patterns = self.program.library(lib).features.version()
            >= dartforge_frontend::features::LanguageVersion::new(3, 0);
        let can = if patterns {
            matches!(l.state, InstanceState::Double(_))
                || self.key_primitive_equality(l, lib)
                || self.open(l)
        } else {
            l.state.is_bool_num_string_or_null()
        };
        if !can {
            return Err(Exception::new(c::CONST_EVAL_TYPE_BOOL_NUM_STRING));
        }
        // `C<int>() == C<String>()` and `<int>[] == <num>[]`: the CFE compares the
        // constants, types included; the analyzer 6.11 only their contents.
        let of_a_class = matches!(
            l.state,
            InstanceState::Generic { .. }
                | InstanceState::List { .. }
                | InstanceState::Set { .. }
                | InstanceState::Map { .. }
        );
        if self.table.for_compile && !unknown && of_a_class && !self.same_type(l.ty, r.ty) {
            return Ok(Some(false));
        }
        if unknown {
            // The same constant is equal to itself unless it is a NaN. An `int` and an
            // integral `double` can be equal too, which are never the same constant.
            let integral = |v: &Value| match v.state {
                InstanceState::Int(_) => true,
                InstanceState::Double(d) => d.is_none_or(|d| d.is_finite() && d.fract() == 0.0),
                _ => false,
            };
            return Ok(match self.compare_unknown(l, r) {
                Some(true) if self.may_be_nan(l) => None,
                Some(false) if integral(l) && integral(r) => None,
                same => same,
            });
        }
        // `0.0 == -0.0`, whose bits differ.
        if let (InstanceState::Double(Some(a)), InstanceState::Double(Some(b))) =
            (&l.state, &r.state)
        {
            return Ok(Some(a == b));
        }
        Ok(self.identical_state(&l.state, &r.state))
    }

    /// `identical` (`isIdentical2`).
    pub fn identical(&mut self, l: &Value, r: &Value) -> Option<bool> {
        let (int, double) = (self.core.int, self.core.double);
        let mixed = (l.ty == int && r.ty == double) || (l.ty == double && r.ty == int);
        if self.table.for_compile
            && let (Some(a), Some(b)) = (l.state.js_number(), r.state.js_number())
        {
            match (a, b) {
                // `===` there (`doubleSpecialCases` of the CFE), and elsewhere the same
                // object: a NaN is itself.
                (Some(a), Some(b)) if self.table.web_target => return Some(a == b),
                (Some(a), Some(b)) if l.ty == double && r.ty == double => {
                    return Some(a.to_bits() == b.to_bits());
                }
                _ if mixed && !self.table.web_target => return Some(false),
                _ => {}
            }
        }
        if mixed {
            return None;
        }
        if l.state.unknown() || r.state.unknown() {
            let same = self.compare_unknown(l, r);
            let nan = self.table.web_target && same == Some(true) && self.may_be_nan(l);
            return same.filter(|_| !nan);
        }
        if !self.both_functions(l, r) && !Self::both_records(l, r) && !self.same_type(l.ty, r.ty) {
            return Some(false);
        }
        self.identical_state(&l.state, &r.state)
    }

    /// Whether two values are the same one when at least one of them is not
    /// known. What is not proven either way is `None`, never `false`: a value
    /// that is not known is neither equal to another nor different from it.
    fn compare_unknown(&mut self, a: &Value, b: &Value) -> Option<bool> {
        if a.variable.is_some() && a.variable == b.variable {
            return Some(true);
        }
        let (known, unknown) = match (a.state.unknown(), b.state.unknown()) {
            (false, true) => (a, b),
            (true, false) => (b, a),
            _ => return None,
        };
        // A value that the type of the other does not have is another value.
        // The type of a function value is not enough for that
        // ([`Engine::both_functions`]).
        let function = matches!(known.state, InstanceState::Function { .. });
        (!function && !self.matches_type(known, unknown.ty)).then_some(false)
    }

    /// Whether `v` is a value that is not known and whose type has `null`.
    fn may_be_null(&self, v: &Value) -> bool {
        v.state.unknown()
            && !matches!(self.table.get(v.ty), Type::Interface { class, nullable: false, .. }
                if Some(*class) != self.core.null_class)
    }

    /// Whether the states of `l` and `r` alone tell the two values apart: for a
    /// compiler, the type of a function follows from the function and its type
    /// arguments, and one type can be written in more than one way.
    fn both_functions(&self, l: &Value, r: &Value) -> bool {
        self.table.for_compile
            && matches!(l.state, InstanceState::Function { .. })
            && matches!(r.state, InstanceState::Function { .. })
    }

    /// Whether two function values have the same type arguments.
    fn same_instantiation(&mut self, a: Option<&[TypeId]>, b: Option<&[TypeId]>) -> bool {
        match (a, b) {
            (Some(a), Some(b)) => {
                a.len() == b.len()
                    && (a.iter().zip(b)).all(|(&a, &b)| {
                        crate::ops::runtime_types_equal(a, b, self.table, self.core)
                    })
            }
            (None, None) => true,
            _ => false,
        }
    }

    /// The arguments of a raw class (`alias_target` `None`) or alias.
    fn default_types(
        &mut self,
        params: &[TypeParamId],
        alias_target: Option<TypeId>,
    ) -> Vec<TypeId> {
        let typedefs = &self.outline.typedefs;
        let aliases = |td: dartforge_elements::model::TypedefId| {
            let d = typedefs.get(td.0 as usize)?;
            Some((d.type_params.to_vec(), d.target_type))
        };
        crate::ops::default_types(params, alias_target, &aliases, self.table, self.core)
    }

    /// Whether two types are the same as constants: `void Function<X>()` and
    /// `void Function<Y>()` are, and so are the types that normalize to one.
    fn same_type(&mut self, a: TypeId, b: TypeId) -> bool {
        if self.table.for_compile {
            return a == b || crate::ops::runtime_types_equal(a, b, self.table, self.core);
        }
        let (a, b) = (self.table.canonical(a), self.table.canonical(b));
        crate::ops::same_type(a, b, self.table)
    }

    /// Whether `i` and `d` have the same numerical value; on the web an `int` is
    /// the `double` it rounds to.
    fn int_equals_double(&self, i: i64, d: f64) -> bool {
        super::value::order_int_double(i, d, self.table.web_target)
            == Some(std::cmp::Ordering::Equal)
    }

    /// `InstanceState.isIdentical` (and `equalEqual`, except for two doubles).
    fn identical_state(&mut self, l: &InstanceState, r: &InstanceState) -> Option<bool> {
        match (l, r) {
            (InstanceState::Bool(a), b) => {
                let a = (*a)?;
                match b {
                    InstanceState::Bool(b) => Some(a == (*b)?),
                    _ => Some(false),
                }
            }
            (InstanceState::Int(a), b) => {
                let a = (*a)?;
                match b {
                    InstanceState::Int(b) => Some(a == (*b)?),
                    InstanceState::Double(b) => Some(self.int_equals_double(a, (*b)?)),
                    _ => Some(false),
                }
            }
            (InstanceState::Double(a), b) => {
                let a = (*a)?;
                if a.is_nan() {
                    return Some(false);
                }
                match b {
                    InstanceState::Double(b) => {
                        let b = (*b)?;
                        if b.is_nan() {
                            return Some(false);
                        }
                        Some(a.to_bits() == b.to_bits())
                    }
                    InstanceState::Int(b) => Some(self.int_equals_double((*b)?, a)),
                    _ => Some(false),
                }
            }
            (InstanceState::Str(a), b) => {
                let a = a.as_ref()?;
                match b {
                    InstanceState::Str(b) => Some(a == b.as_ref()?),
                    _ => Some(false),
                }
            }
            (InstanceState::Null { .. }, b) => Some(b.is_null()),
            (InstanceState::Symbol(a), b) => {
                let a = a.as_ref()?;
                match b {
                    InstanceState::Symbol(b) => Some(a == b.as_ref()?),
                    _ => Some(false),
                }
            }
            (InstanceState::Type(a), b) => {
                let a = (*a)?;
                match b {
                    InstanceState::Type(b) => Some(self.same_type(a, (*b)?)),
                    _ => Some(false),
                }
            }
            (
                InstanceState::Function {
                    element: a,
                    args: x,
                    alias: p,
                },
                b,
            ) => match b {
                InstanceState::Function {
                    element: b,
                    args: y,
                    alias: q,
                } => Some(a == b && p == q && self.same_instantiation(x.as_deref(), y.as_deref())),
                _ => Some(false),
            },
            // Two equal records are one constant for the CFE; the analyzer does not say it.
            (InstanceState::Record { .. }, _) => {
                let (web, known) = (self.table.web_target, self.table.for_compile);
                self.compare_states(l, r, web).filter(|same| known || !same)
            }
            _ => {
                let web = self.table.web_target;
                self.compare_states(l, r, web)
            }
        }
    }

    /// `DartObjectImpl`'s `==` (the structural equality of map keys and set
    /// elements).
    pub fn equal(&mut self, a: &Value, b: &Value) -> bool {
        self.equal_in(a, b, false)
    }

    /// [`Engine::equal`], or with `web` whether two constants are the same one
    /// on the web: a number is the other kind of number with the same
    /// JavaScript value (not `-0.0` and `0`), and two records with the same
    /// fields are the same whatever their field types (`(1,)` and `(1.0,)`).
    /// Two keys of a constant set or map there are compared with `==`
    /// instead ([`Engine::web_key_equal`]).
    pub(super) fn equal_in(&mut self, a: &Value, b: &Value, web: bool) -> bool {
        self.compare(a, b, web) == Some(true)
    }

    /// Whether two keys of a constant set or map on the web are `==`
    /// ([`KeyIndex::for_constants`]): two numbers by their value (`-0.0` is
    /// `0`), two records by their fields (`Record.==`), and any other two
    /// when they are the same constant ([`Engine::equal_in`]).
    pub(super) fn web_key_equal(&mut self, a: &Value, b: &Value) -> bool {
        self.web_key_equal_in(a, b, &mut HashMap::new())
    }

    /// [`Engine::web_key_equal`], with the pairs of records already compared
    /// (by their addresses, [`shared_part`]): a record that is in a key many
    /// times is compared once with each other one.
    fn web_key_equal_in(
        &mut self,
        a: &Value,
        b: &Value,
        memo: &mut HashMap<(usize, usize), bool>,
    ) -> bool {
        let number = |v: &Value| match v.state {
            InstanceState::Int(Some(i)) => Some(i as f64),
            InstanceState::Double(Some(d)) => Some(d),
            _ => None,
        };
        if let (Some(x), Some(y)) = (number(a), number(b)) {
            return x == y;
        }
        let (
            InstanceState::Record {
                positional: p1,
                named: n1,
            },
            InstanceState::Record {
                positional: p2,
                named: n2,
            },
        ) = (&a.state, &b.state)
        else {
            return self.equal_in(a, b, true);
        };
        if p1.len() != p2.len() || n1.len() != n2.len() {
            return false;
        }
        // The same constant is `==` (and so is a record holding the same NaN).
        if self.equal_in(a, b, true) {
            return true;
        }
        let parts = (Rc::as_ptr(p1).addr(), Rc::as_ptr(p2).addr());
        if let Some(&known) = memo.get(&parts) {
            return known;
        }
        let same = p1
            .iter()
            .zip(p2.iter())
            .all(|(x, y)| self.web_key_equal_in(x, y, memo))
            && n1.iter().all(|(name, x)| {
                n2.iter()
                    .find(|(other, _)| other == name)
                    .is_some_and(|(_, y)| self.web_key_equal_in(x, y, memo))
            });
        memo.insert(parts, same);
        same
    }

    /// Whether two constants are the same one, `None` when a value that is not
    /// known decides it ([`Engine::compare_unknown`]).
    fn compare(&mut self, a: &Value, b: &Value, web: bool) -> Option<bool> {
        if a.state.unknown() || b.state.unknown() {
            return self.compare_unknown(a, b);
        }
        let numbers =
            |v: &Value| matches!(v.state, InstanceState::Int(_) | InstanceState::Double(_));
        let comparable = self.both_functions(a, b)
            || Self::both_records(a, b)
            || self.same_type(a.ty, b.ty)
            || (web && numbers(a) && numbers(b));
        if !comparable {
            return Some(false);
        }
        let (Some(x), Some(y)) = (shared_part(&a.state), shared_part(&b.state)) else {
            return self.compare_states(&a.state, &b.state, web);
        };
        if x == y && self.table.for_compile {
            return Some(true);
        }
        // A part that is in a constant many times is compared once.
        if let Some(&r) = self.compared.as_ref().and_then(|c| c.get(&(x, y, web))) {
            return r;
        }
        let outermost = self.compared.is_none();
        if outermost {
            self.compared = Some(HashMap::new());
        }
        let r = self.compare_states(&a.state, &b.state, web);
        if outermost {
            self.compared = None;
        } else if let Some(compared) = &mut self.compared {
            compared.insert((x, y, web), r);
        }
        r
    }

    /// Two records, which are compared by their fields: the type of each says the
    /// same and less, since that of a field that is not known is not either.
    fn both_records(a: &Value, b: &Value) -> bool {
        let record = |v: &Value| matches!(v.state, InstanceState::Record { .. });
        record(a) && record(b)
    }

    /// Whether all the pairs are the same: one that differs decides, and
    /// without it one that is not known leaves the answer open.
    fn compare_all<'v>(
        &mut self,
        pairs: impl Iterator<Item = (&'v Value, &'v Value)>,
        web: bool,
    ) -> Option<bool> {
        let mut all = Some(true);
        for (a, b) in pairs {
            match self.compare(a, b, web) {
                Some(true) => {}
                Some(false) => return Some(false),
                None => all = None,
            }
        }
        all
    }

    /// [`Engine::compare`] of two known states.
    fn compare_states(&mut self, a: &InstanceState, b: &InstanceState, web: bool) -> Option<bool> {
        match (a, b) {
            (InstanceState::Bool(x), InstanceState::Bool(y)) => Some(x == y),
            (InstanceState::Int(x), InstanceState::Int(y)) => Some(x == y),
            (InstanceState::Double(x), InstanceState::Double(y)) => {
                Some(x.map(f64::to_bits) == y.map(f64::to_bits))
            }
            (InstanceState::Int(Some(i)), InstanceState::Double(Some(d)))
            | (InstanceState::Double(Some(d)), InstanceState::Int(Some(i)))
                if web =>
            {
                Some((*i as f64).to_bits() == d.to_bits())
            }
            (InstanceState::Str(x), InstanceState::Str(y)) => Some(x == y),
            (InstanceState::Null { .. }, InstanceState::Null { .. }) => Some(true),
            (InstanceState::Symbol(x), InstanceState::Symbol(y)) => Some(x == y),
            (InstanceState::Type(Some(x)), InstanceState::Type(Some(y))) => {
                Some(self.same_type(*x, *y))
            }
            (
                InstanceState::Function {
                    element: x,
                    args: p,
                    alias: s,
                },
                InstanceState::Function {
                    element: y,
                    args: q,
                    alias: t,
                },
            ) => Some(x == y && s == t && self.same_instantiation(p.as_deref(), q.as_deref())),
            (InstanceState::List { elements: x, .. }, InstanceState::List { elements: y, .. })
            | (InstanceState::Set { elements: x, .. }, InstanceState::Set { elements: y, .. }) => {
                if x.len() != y.len() {
                    return Some(false);
                }
                self.compare_all(x.iter().zip(y.iter()), web)
            }
            // Two constant maps are the same with the same entries in the same order
            // (`MapConstant` of the CFE); the analyzer 6.11 ignores the order.
            (InstanceState::Map { entries: x, .. }, InstanceState::Map { entries: y, .. })
                if self.table.for_compile =>
            {
                if x.len() != y.len() {
                    return Some(false);
                }
                let pairs = (x.iter().zip(y.iter())).flat_map(|((k, v), (l, w))| [(k, l), (v, w)]);
                self.compare_all(pairs, web)
            }
            (InstanceState::Map { entries: x, .. }, InstanceState::Map { entries: y, .. }) => {
                if x.len() != y.len() {
                    return Some(false);
                }
                let mut all = Some(true);
                for (k, v) in x.iter() {
                    let mut found = Some(false);
                    for (k2, v2) in y.iter() {
                        match self.compare_all([(k, k2), (v, v2)].into_iter(), web) {
                            Some(true) => {
                                found = Some(true);
                                break;
                            }
                            Some(false) => {}
                            None => found = None,
                        }
                    }
                    match found {
                        Some(true) => {}
                        Some(false) => return Some(false),
                        None => all = None,
                    }
                }
                all
            }
            (
                InstanceState::Record {
                    positional: p1,
                    named: n1,
                },
                InstanceState::Record {
                    positional: p2,
                    named: n2,
                },
            ) => {
                if p1.len() != p2.len() || n1.len() != n2.len() {
                    return Some(false);
                }
                let mut pairs: Vec<(&Value, &Value)> = p1.iter().zip(p2.iter()).collect();
                for (n, v) in n1.iter() {
                    let Some((_, w)) = n2.iter().find(|(m, _)| m == n) else {
                        return Some(false);
                    };
                    pairs.push((v, w));
                }
                self.compare_all(pairs.into_iter(), web)
            }
            (
                InstanceState::Generic { fields: x, .. },
                InstanceState::Generic { fields: y, .. },
            ) => {
                // Two constants of an enum are told apart by their position.
                let index = |fields: &[(Field, Value)]| {
                    fields.iter().find_map(|(f, v)| match (f, &v.state) {
                        (Field::Index, InstanceState::Int(Some(i))) => Some(*i),
                        _ => None,
                    })
                };
                if let (Some(i), Some(j)) = (index(x), index(y)) {
                    return Some(i == j);
                }
                if x.len() != y.len() {
                    return Some(false);
                }
                let mut pairs: Vec<(&Value, &Value)> = Vec::new();
                for (k, v) in x.iter() {
                    let Some((_, w)) = y.iter().find(|(k2, _)| k == k2) else {
                        return Some(false);
                    };
                    pairs.push((v, w));
                }
                self.compare_all(pairs.into_iter(), web)
            }
            _ => Some(false),
        }
    }

    /// `hasPrimitiveEquality`.
    pub fn primitive_equality(&mut self, v: &Value, lib: LibraryId) -> bool {
        self.primitive_equality_in(v, lib, false)
    }

    /// Whether `v` can be an element of a constant set, a key of a constant
    /// map, the value of a `case` of a switch without patterns or the left of `==`: the
    /// [`Engine::primitive_equality`] of the analyzer (the VM's), but on the
    /// web (`TypeTable::web_target`) a finite integral double has it too, as
    /// in the CFE there (`hasPrimitiveEqual` asks `JsConstantIntFolder.isInt`,
    /// which takes every finite double with no fraction, `-0.0` and `1e300`
    /// included). `dart2js` and `dartdevc` 3.6.2 take `const {0.0: 1}`,
    /// `const {1.0}` and, in a library at 2.19, `case 1.0:`; they refuse
    /// `0.5`, `NaN` and the infinities there, as the VM refuses every double.
    pub fn key_primitive_equality(&mut self, v: &Value, lib: LibraryId) -> bool {
        self.primitive_equality_in(v, lib, true)
    }

    fn primitive_equality_in(&mut self, v: &Value, lib: LibraryId, key: bool) -> bool {
        match &v.state {
            InstanceState::Record {
                positional: positional_args,
                named: named_args,
            } => {
                let (p, n) = (positional_args.clone(), named_args.clone());
                p.iter().all(|x| self.primitive_equality_in(x, lib, key))
                    && n.iter()
                        .all(|(_, x)| self.primitive_equality_in(x, lib, key))
            }
            // One that is not known can be `null`, or of a class below that of its type; what
            // the SDK declares or creates is of the class itself.
            InstanceState::Generic { unknown: true, .. }
                if key && self.table.for_compile && (!v.unread || self.may_be_null(v)) =>
            {
                true
            }
            InstanceState::Generic { .. } => {
                let Type::Interface { class, .. } = self.table.get(v.ty).clone() else {
                    return false;
                };
                let patterns = self.program.library(lib).features.version()
                    >= dartforge_frontend::features::LanguageVersion::new(3, 0);
                let eq = self.interner.lookup("==");
                let hash = self.interner.lookup("hashCode");
                let of_object = |m: &Engine<'_>, s: Option<SymbolId>| match s
                    .and_then(|s| m.concrete_member(class, s))
                {
                    Some(c) => Some(c) == m.core.object_class,
                    None => true,
                };
                of_object(self, eq) && (!patterns || of_object(self, hash))
            }
            // On the web an integral double, and one whose value is not known, which may
            // be integral.
            InstanceState::Double(None) => {
                key && self.table.for_compile && (self.table.web_target || self.may_be_null(v))
            }
            InstanceState::Double(Some(d)) => {
                key && self.table.web_target && d.is_finite() && d.fract() == 0.0
            }
            _ => true,
        }
    }

    /// The class that declares the concrete instance member `the_name` as seen from
    /// `c` (superclasses and mixins, in lookup order).
    fn concrete_member(&self, c: ClassId, the_name: SymbolId) -> Option<ClassId> {
        let mut current = Some(c);
        // A program with errors may have a cycle of superclasses, and no chain of them is
        // longer than the classes of the program.
        for _ in &self.program.classes {
            let k = current?;
            let cls = self.program.class(k);
            if let Some(f) = cls.instance_members.get(&the_name)
                && !self.program.function(*f).abstract_
            {
                return Some(k);
            }
            for m in cls.mixin_classes.iter().rev() {
                if let Some(f) = self.program.class(*m).instance_members.get(&the_name)
                    && !self.program.function(*f).abstract_
                {
                    return Some(*m);
                }
            }
            current = cls.supertype_class;
        }
        None
    }

    // -- Names -----------------------------------------------------------------

    /// The type of the literal `dynamic` or `Never`, with or without a prefix, for an
    /// expression without a resolution.
    pub(super) fn core_type_literal(&self, u: UnitId, e: ExprId) -> Option<TypeId> {
        let a = self.ast(u);
        let name = match &a.expr(e).kind {
            ExprKind::Identifier(n) => self.interner.resolve(n.sym),
            _ => (self.body.units.get(u.0 as usize)?).prefixed_core_type(a, self.interner, e)?,
        };
        match name {
            "dynamic" => Some(self.core.dynamic_),
            "Never" => Some(self.core.never),
            _ => None,
        }
    }

    fn property(
        &mut self,
        cx: &Ctx,
        e: ExprId,
        tgt: ExprId,
        the_name: ast::Name,
        in_const: bool,
    ) -> R {
        let u = cx.unit;
        // `p.C.new` with a deferred `p`: to the front end it is no constant, with the error of
        // `p.C`; the analyzer does not look at the prefix of a constructor.
        let deferred = self.behind_deferred_prefix(u, e);
        if deferred
            && self.table.for_compile
            && let Constant::Invalid(i) = self.evaluate(cx, tgt, in_const)
        {
            return Constant::Invalid(i);
        }
        if let Some(k) = self.extension_primary_tearoff(u, e) {
            return self.constructor_reference(cx, e, Function::Primary(k));
        }
        if deferred
            && !self.table.for_compile
            && matches!(
                self.resolved(u, e),
                Some(Resolved::Constructor(_) | Resolved::ForwardedConstructor { .. })
            )
        {
            return self.constant_value(cx, e, e, true);
        }
        let a = self.ast(u);
        let simple_target = matches!(a.expr(tgt).kind, ExprKind::Identifier(_));
        let res_target = self.resolved(u, tgt).cloned();
        match res_target {
            // A top-level constant imported with a prefix; for a deferred prefix,
            // the deferred library error at the name (`visitPrefixedIdentifier`,
            // 3.6.2 `evaluation.dart:1108-1115`).
            Some(Resolved::Prefix(_)) | Some(Resolved::Element(Element::Prefix(..))) => {
                if self.deferred_prefix(u, tgt) {
                    return self.deferred_library_error(u, e, the_name.span);
                }
                return self.constant_value(cx, e, e, true);
            }
            // `p.Ext.m` (`visitPropertyAccess`, `:1176-1185`): with `p`
            // deferred, the error at the extension's name.
            Some(Resolved::Element(Element::Extension(_))) => {
                if let ExprKind::Property {
                    target: p,
                    name: ext_name,
                    ..
                } = &a.expr(tgt).kind
                    && matches!(
                        self.resolved(u, *p),
                        Some(Resolved::Prefix(_)) | Some(Resolved::Element(Element::Prefix(..)))
                    )
                    && self.deferred_prefix(u, *p)
                {
                    let sp = ext_name.span;
                    return self.deferred_library_error(u, e, sp);
                }
                return self.constant_value(cx, e, e, true);
            }
            _ => {}
        }
        if let Some(Resolved::Element(Element::Class(k))) = &res_target
            && self.program.class(*k).kind == ClassKind::ExtensionType
            && !simple_target
        {
            // `p.E.zero` with a deferred `p`: the error is at the type, as for a class.
            if deferred && let ExprKind::Property { name: written, .. } = &a.expr(tgt).kind {
                return self.deferred_library_error(u, e, written.span);
            }
            return self.constant_value(cx, e, e, true);
        }
        let prefix = match self.evaluate(cx, tgt, in_const) {
            Constant::Value(v) => v,
            i => return i,
        };
        // `a?.length` of a value that may be null may be null too.
        if Some(the_name.sym) == self.sym_length
            && self.is_cfe_access(u, e)
            && self.may_be_null(&prefix)
        {
            let t = self.the_static(u, e);
            return Constant::Value(self.unknown(t));
        }
        let prefix = if Some(the_name.sym) == self.sym_length {
            self.expected(prefix, self.core.string)
        } else {
            prefix
        };
        // `a?.length` with a value goes on to the length.
        if self.is_cfe_access(u, e)
            && (prefix.state.is_null() || Some(the_name.sym) != self.sym_length)
        {
            return Constant::Value(prefix);
        }
        let is_interface = simple_target
            && matches!(
                res_target,
                Some(Resolved::Element(Element::Class(_) | Element::Typedef(_)))
            );
        // `C<T>.new`, `C.the_name`: the `ConstructorReference` (constructor
        // tear-off), not a property access on the `Type`.
        if matches!(
            self.resolved(u, e),
            Some(Resolved::Constructor(_) | Resolved::ForwardedConstructor { .. })
        ) {
            return self.constant_value(cx, e, e, true);
        }
        if !is_interface && let Some(r) = self.property_access(u, e, &prefix, the_name) {
            return r;
        }
        self.constant_value(cx, e, e, true)
    }

    /// Is `e` a property access that only the CFE evaluates, to the value of its
    /// target? They are `null?.a`, `a?.length` when `a` is null, and the
    /// representation read from a creation, `X(1).i` (`x.i` is not a constant).
    pub fn is_cfe_access(&self, u: UnitId, e: ExprId) -> bool {
        let a = self.ast(u);
        let ExprKind::Property {
            target,
            name,
            null_aware,
        } = &a.expr(e).kind
        else {
            return false;
        };
        if !self.table.for_compile {
            return false;
        }
        let of_representation = matches!(
            self.resolved(u, e),
            Some(Resolved::Member { member: MemberRef::Variable(v), .. })
                if matches!(self.program.variable(*v).node, VariableRef::Representation { .. })
        );
        match &a.expr(*target).kind {
            ExprKind::Null => *null_aware,
            ExprKind::Call { .. }
            | ExprKind::InstanceCreation { .. }
            | ExprKind::Unary {
                op: UnaryOp::NullAssert,
                ..
            } if of_representation => true,
            _ => *null_aware && Some(name.sym) == self.sym_length,
        }
    }

    /// The extension type whose primary constructor `e` tears off (`X.new`, `.new`),
    /// which is not an element and stays unresolved.
    pub fn extension_primary_tearoff(&self, u: UnitId, e: ExprId) -> Option<ClassId> {
        if self.denoted(u, e).is_some() {
            return None;
        }
        let a = self.ast(u);
        let (declaration, name) = match &a.expr(e).kind {
            ExprKind::Property { target, name, .. } => (*target, name),
            // The declaration is the context's.
            ExprKind::DotShorthand { name, .. } => (e, name),
            _ => return None,
        };
        self.named_class(u, declaration)
            .filter(|k| self.extension_primary_of(u, *k, Some(name.sym)).is_some())
    }

    /// Is `e` a constant that a declaration has without a `const` variable: the
    /// `values` of an enum or the tear-off of a static method, with or without
    /// an import prefix? The analyzer of 3.6 refuses the static method of an
    /// extension and the one that has both a prefix and a declaration in front
    /// of its name; the CFE and the later analyzers have one rule for all.
    pub fn is_constant_of_declaration(&self, u: UnitId, e: ExprId) -> bool {
        let function = match self.denoted(u, e).as_deref() {
            Some(
                Resolved::Element(Element::Function(f))
                | Resolved::Member {
                    member: MemberRef::Function(f),
                    ..
                }
                | Resolved::ExtensionMember { member: f, .. },
            ) => self.program.function(*f),
            _ => return false,
        };
        if super::enum_values_owner(self.program, function).is_some() {
            return true;
        }
        (self.table.for_compile || self.later_analyzer(u))
            && function.static_
            && function.kind == FunctionKind::Function
    }

    /// Whether the rules of the analyzer are those of a version after 3.6.
    fn later_analyzer(&self, u: UnitId) -> bool {
        !self.table.for_compile
            && self.program.library_reference(self.program.unit(u).library)
                != dartforge_diagnostics::AnalyzerReference::V3_6
    }

    /// Does the analyzer accept `e` as a constant without looking at its
    /// deferred prefix? A constructor, and a type for the later analyzers.
    pub fn analyzer_ignores_prefix(&self, u: UnitId, e: ExprId) -> bool {
        match self.resolved(u, e) {
            Some(Resolved::Constructor(_) | Resolved::ForwardedConstructor { .. }) => {
                !self.table.for_compile
            }
            Some(Resolved::Element(Element::Class(_) | Element::Typedef(_))) => {
                self.later_analyzer(u)
            }
            _ => !self.table.for_compile && self.extension_primary_tearoff(u, e).is_some(),
        }
    }

    /// Does the path `e` (`p.a`, `p.C.a`, `p.C<int>.new`) start with a deferred
    /// prefix? Nothing behind one is a constant.
    pub fn behind_deferred_prefix(&self, u: UnitId, e: ExprId) -> bool {
        let a = self.ast(u);
        let mut root = e;
        while let ExprKind::Property { target, .. } | ExprKind::TypeArguments { target, .. } =
            &a.expr(root).kind
        {
            root = *target;
        }
        let is_prefix = matches!(
            self.resolved(u, root),
            Some(Resolved::Prefix(_) | Resolved::Element(Element::Prefix(..)))
        );
        is_prefix && self.deferred_prefix(u, root)
    }

    /// The class that `r` names, also through a `typedef` of an extension type.
    fn extension_type_named(&self, r: &Resolved) -> Option<ClassId> {
        match r {
            Resolved::Element(Element::Class(k)) => Some(*k),
            Resolved::Element(Element::Typedef(t)) => {
                match self
                    .table
                    .get(self.outline.typedefs[t.0 as usize].target_type)
                {
                    Type::ExtensionType { decl, .. } => Some(*decl),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// `PrefixedIdentifier.isDeferred` (3.6.2 `ast.dart:14386-14396`): the prefix
    /// `p` (an identifier) belongs to exactly one import of the unit, and that
    /// import is `deferred`.
    fn deferred_prefix(&self, u: UnitId, p: ExprId) -> bool {
        let ExprKind::Identifier(n) = &self.ast(u).expr(p).kind else {
            return false;
        };
        self.deferred_prefix_name(u, n.sym)
    }

    /// [`Self::deferred_prefix`] by the name of the prefix. A part sees the
    /// prefixes of the file that includes it, unless it has an import with the
    /// same one.
    pub(super) fn deferred_prefix_name(&self, u: UnitId, prefix: SymbolId) -> bool {
        let lib = self.program.library(self.program.unit(u).library);
        let mut file = Some(u);
        for _ in 0..lib.units.len() {
            let Some(unit) = file else { break };
            let mut imports =
                (lib.imports.iter()).filter(|i| i.unit == unit && i.prefix == Some(prefix));
            if let Some(i) = imports.next() {
                return i.deferred && imports.next().is_none();
            }
            file = lib.unit_parents.get(&unit).copied();
        }
        false
    }

    /// `_getDeferredLibraryError` (3.6.2 `evaluation.dart:1873-1933`): the code
    /// from the first ancestor of `no` that decides it, at `tgt`; with none,
    /// `INVALID_CONSTANT` at `no` itself.
    fn deferred_library_error(&self, u: UnitId, no: ExprId, tgt: Span) -> R {
        match self.deferred_library_code(u, no) {
            Some(code) => Constant::Invalid(Box::new(self.error(u, tgt, code))),
            None => self.inv(u, no, c::INVALID_CONSTANT),
        }
    }

    /// The ascent of `_getDeferredLibraryError`: `Annotation`, `DefaultFormalParameter`,
    /// `IfElement` whose condition is `no` itself, `InstanceCreationExpression`,
    /// `ListLiteral`, `MapLiteralEntry` (key or value, by the child), `RecordLiteral`,
    /// `SetOrMapLiteral`, `SpreadElement`, `SwitchCase` (the old one), `SwitchPatternCase`
    /// and `VariableDeclaration`. The parents come from `dartforge_frontend::parents`;
    /// where the parent is not an expression (statement, pattern, default value…),
    /// the ascent continues through the smallest expression that contains the
    /// fragment (a function expression, a `switch` expression, the collection of
    /// an `if (… case …)`).
    fn deferred_library_code(&self, u: UnitId, no: ExprId) -> Option<Code> {
        let a = self.ast(u);
        let parents = crate::typed_lints::unit_parents(self.program, u);
        let lib = self.program.unit(u).library;
        let before_3 = self.program.library(lib).features.version()
            < dartforge_frontend::features::LanguageVersion::new(3, 0);
        let contains = |of: Span, sp: Span| of.start <= sp.start && sp.end <= of.end;
        let mut current = no;
        for _ in 0..a.exprs.len() + 1 {
            let sp = a.expr(current).span;
            let next_ = match parents.parent(current) {
                dartforge_frontend::parents::Parent::Expr(p) => Some(p),
                dartforge_frontend::parents::Parent::Annotation => {
                    return Some(c::INVALID_ANNOTATION_CONSTANT_VALUE_FROM_DEFERRED_LIBRARY);
                }
                dartforge_frontend::parents::Parent::Variable { .. } => {
                    return Some(
                        c::CONST_INITIALIZED_WITH_NON_CONSTANT_VALUE_FROM_DEFERRED_LIBRARY,
                    );
                }
                // `EnumConstantArguments` → `EnumConstantDeclaration` →
                // `EnumDeclaration`: none decides.
                dartforge_frontend::parents::Parent::EnumConstant => return None,
                dartforge_frontend::parents::Parent::ConstantPattern { .. } => {
                    // In the `case` of a `switch` statement, the case's code.
                    let in_case = a.stmts.iter().any(|s| match &s.kind {
                        ast::StmtKind::Switch { cases, .. } => cases
                            .iter()
                            .any(|k| k.pattern.is_some_and(|p| contains(a.pattern(p).span, sp))),
                        _ => false,
                    });
                    if in_case {
                        return Some(if before_3 {
                            c::NON_CONSTANT_CASE_EXPRESSION_FROM_DEFERRED_LIBRARY
                        } else {
                            c::PATTERN_CONSTANT_FROM_DEFERRED_LIBRARY
                        });
                    }
                    None
                }
                dartforge_frontend::parents::Parent::Boundary => {
                    let pattern =
                        |ps: &[ast::Parameter]| ps.iter().any(|p| p.default_value == Some(current));
                    fn nested(ps: &[ast::Parameter], current: ExprId) -> bool {
                        ps.iter().any(|p| {
                            p.default_value == Some(current)
                                || p.function_parameters
                                    .as_deref()
                                    .is_some_and(|fs| nested(fs, current))
                        })
                    }
                    let is_pattern = a.members.iter().any(|m| matches!(&m.kind, ast::MemberKind::Constructor(k) if pattern(&k.parameters) || nested(&k.parameters, current)))
                        || a.functions.iter().any(|f| f.parameters.as_deref().is_some_and(|ps| nested(ps, current)))
                        || a.types.iter().any(|t| matches!(&t.kind, ast::TypeKind::Function { parameters, .. } if nested(parameters, current)));
                    if is_pattern {
                        return Some(c::NON_CONSTANT_DEFAULT_VALUE_FROM_DEFERRED_LIBRARY);
                    }
                    None
                }
            };
            // A parent that is not an expression: the smallest expression containing
            // the fragment.
            let p = match next_ {
                Some(p) => p,
                None => {
                    let mut best: Option<(usize, ExprId)> = None;
                    for (i, x) in a.exprs.iter().enumerate() {
                        let id = ExprId(i as u32);
                        if id == current || !contains(x.span, sp) || x.span == sp {
                            continue;
                        }
                        let size = x.span.end - x.span.start;
                        if best.is_none_or(|(t, _)| size < t) {
                            best = Some((size, id));
                        }
                    }
                    match best {
                        Some((_, id)) => id,
                        None => return None,
                    }
                }
            };
            if let Some(code) = self.role_on_ascent(u, p, sp, no) {
                return Some(code);
            }
            current = p;
        }
        None
    }

    /// The code that expression `p`, parent of fragment `child`, decides in the
    /// ascent.
    fn role_on_ascent(&self, u: UnitId, p: ExprId, child: Span, no: ExprId) -> Option<Code> {
        let a = self.ast(u);
        let contains = |of: Span, sp: Span| of.start <= sp.start && sp.end <= of.end;
        // The collection element that contains the child, from deepest to
        // shallowest.
        fn the_element(
            a: &ast::Ast,
            el: &ast::CollectionElement,
            child: Span,
            no: ExprId,
            contains: &dyn Fn(Span, Span) -> bool,
        ) -> Option<Option<Code>> {
            let span = |e: ExprId| a.expr(e).span;
            match el {
                ast::CollectionElement::Expression(e)
                | ast::CollectionElement::NullAwareExpression(e) => {
                    contains(span(*e), child).then_some(None)
                }
                ast::CollectionElement::MapEntry { key, value, .. } => {
                    if contains(span(*key), child) {
                        Some(Some(c::NON_CONSTANT_MAP_KEY_FROM_DEFERRED_LIBRARY))
                    } else if contains(span(*value), child) {
                        Some(Some(c::NON_CONSTANT_MAP_VALUE_FROM_DEFERRED_LIBRARY))
                    } else {
                        None
                    }
                }
                ast::CollectionElement::Spread { value, .. } => contains(span(*value), child)
                    .then_some(Some(c::SPREAD_EXPRESSION_FROM_DEFERRED_LIBRARY)),
                ast::CollectionElement::If {
                    condition,
                    case_pattern,
                    guard,
                    then,
                    else_,
                } => {
                    for sub in std::iter::once(&**then).chain(else_.as_deref()) {
                        if let Some(r) = the_element(a, sub, child, no, contains) {
                            return Some(r);
                        }
                    }
                    let inside = contains(span(*condition), child)
                        || case_pattern.is_some_and(|p| contains(a.pattern(p).span, child))
                        || guard.is_some_and(|g| contains(span(g), child));
                    if !inside {
                        return None;
                    }
                    Some(
                        (*condition == no).then_some(c::IF_ELEMENT_CONDITION_FROM_DEFERRED_LIBRARY),
                    )
                }
                ast::CollectionElement::For {
                    condition,
                    updates,
                    body,
                    ..
                } => {
                    if let Some(r) = the_element(a, body, child, no, contains) {
                        return Some(r);
                    }
                    let inside = condition.is_some_and(|x| contains(span(x), child))
                        || updates.iter().any(|x| contains(span(*x), child));
                    inside.then_some(None)
                }
                ast::CollectionElement::ForIn { iterable, body, .. } => {
                    if let Some(r) = the_element(a, body, child, no, contains) {
                        return Some(r);
                    }
                    contains(span(*iterable), child).then_some(None)
                }
            }
        }
        match &a.expr(p).kind {
            ExprKind::InstanceCreation { .. } => {
                Some(c::CONST_CONSTRUCTOR_CONSTANT_FROM_DEFERRED_LIBRARY)
            }
            ExprKind::Call { target, .. }
                if matches!(self.resolved(u, p), Some(Resolved::Constructor(_)))
                    || self.called_extension_primary(u, *target).is_some() =>
            {
                Some(c::CONST_CONSTRUCTOR_CONSTANT_FROM_DEFERRED_LIBRARY)
            }
            ExprKind::Record { .. } => Some(c::NON_CONSTANT_RECORD_FIELD_FROM_DEFERRED_LIBRARY),
            ExprKind::List { elements, .. } | ExprKind::SetOrMap { elements, .. } => {
                let from_literal = if matches!(a.expr(p).kind, ExprKind::List { .. }) {
                    c::NON_CONSTANT_LIST_ELEMENT_FROM_DEFERRED_LIBRARY
                } else {
                    c::SET_ELEMENT_FROM_DEFERRED_LIBRARY
                };
                for el in elements.iter() {
                    if let Some(r) = the_element(a, el, child, no, &contains) {
                        return Some(r.unwrap_or(from_literal));
                    }
                }
                Some(from_literal)
            }
            _ => None,
        }
    }

    /// `_evaluatePropertyAccess`.
    fn property_access(
        &mut self,
        u: UnitId,
        e: ExprId,
        tgt: &Value,
        the_name: ast::Name,
    ) -> Option<R> {
        let res = self.resolved(u, e).cloned();
        let static_ = |m: &Engine<'_>, f: FunctionElementId| m.program.function(f).static_;
        match &res {
            Some(Resolved::Member {
                member: MemberRef::Function(f),
                ..
            }) if static_(self, *f) => return None,
            Some(Resolved::Member {
                member: MemberRef::Variable(v),
                ..
            }) if self.program.variable(*v).static_ => return None,
            Some(Resolved::ExtensionMember { .. }) => {
                return Some(self.inv(u, e, c::CONST_EVAL_EXTENSION_METHOD));
            }
            Some(Resolved::Member { class, .. })
                if self.program.class(*class).kind == ClassKind::ExtensionType =>
            {
                return Some(self.inv(u, e, c::CONST_EVAL_EXTENSION_TYPE_METHOD));
            }
            _ => {}
        }
        if Some(the_name.sym) == self.sym_length && tgt.ty == self.core.string {
            return Some(match tgt.state.length() {
                Ok(s) => Constant::Value(Value::new(self.core.int, s)),
                Err(x) => self.exception(u, e, x),
            });
        }
        let mut i = self.error(u, self.span(u, e), c::CONST_EVAL_PROPERTY_ACCESS);
        i.args = vec![
            self.interner.resolve(the_name.sym).to_string(),
            self.format(tgt.ty),
        ];
        Some(Constant::Invalid(Box::new(i)))
    }

    /// The class that the expression `e` names, with or without an import prefix and
    /// type arguments: `E`, `p.E`, `E<int>`.
    fn named_class(&self, u: UnitId, e: ExprId) -> Option<ClassId> {
        let e = match &self.ast(u).expr(e).kind {
            ExprKind::TypeArguments { target, .. } => *target,
            _ => e,
        };
        self.extension_type_named(self.resolved(u, e)?)
    }

    /// The extension type whose primary constructor, which is not an element, a call of
    /// `tgt` invokes, and whether it is `const`: `E(1)`, `p.E(1)`, `E<int>(1)`, `E.name(1)`,
    /// `.name(1)`.
    pub(super) fn called_extension_primary(
        &self,
        u: UnitId,
        tgt: ExprId,
    ) -> Option<(ClassId, bool)> {
        let (k, the_name) = match &self.ast(u).expr(tgt).kind {
            // The declaration is the context's.
            ExprKind::DotShorthand { name, .. } => (self.named_class(u, tgt)?, Some(name.sym)),
            _ if let Some(k) = self.named_class(u, tgt) => (k, None),
            ExprKind::Property { target, name, .. } => {
                (self.named_class(u, *target)?, Some(name.sym))
            }
            _ => return None,
        };
        (self.extension_primary_of(u, k, the_name)).map(|et| (k, et.const_))
    }

    /// [`Self::called_extension_primary`] of the creation `e` with a keyword, whose
    /// written constructor is `the_name`.
    pub(super) fn created_extension_primary(
        &self,
        u: UnitId,
        e: ExprId,
        the_name: Option<SymbolId>,
    ) -> Option<(ClassId, bool)> {
        if self.resolved(u, e).is_some() {
            return None;
        }
        let Type::ExtensionType { decl, .. } = self.table.get(self.the_static(u, e)) else {
            return None;
        };
        (self.extension_primary_of(u, *decl, the_name)).map(|et| (*decl, et.const_))
    }

    /// The type that the class `k` with `args` denotes when it is written as an
    /// expression: the one of the same text in an annotation, with the
    /// extension types erased.
    fn type_of_class(&mut self, k: ClassId, args: Vec<TypeId>) -> TypeId {
        let class = self.program.class(k);
        let t = if class.kind == ClassKind::ExtensionType {
            Type::ExtensionType {
                decl: k,
                args: args.into_boxed_slice(),
                nullable: false,
            }
        } else if Some(k) == self.core.null_class {
            Type::Null
        } else if Some(class.library) == self.core.async_library
            && self.interner.resolve(class.name) == "FutureOr"
        {
            Type::FutureOr {
                arg: args.first().copied().unwrap_or(self.core.dynamic_),
                nullable: false,
            }
        } else {
            Type::Interface {
                class: k,
                args: args.into_boxed_slice(),
                nullable: false,
            }
        };
        let t = self.table.intern(t);
        self.erase(t)
    }

    /// The type of the literal `target<type_args>` (`C<int>`, `p.C<int>`, or a
    /// type alias), with the type parameters of the constructor's lexical
    /// environment replaced. `None` when an argument was not recorded, their
    /// number is wrong or a type parameter is left: that value is not known.
    fn instantiated_literal(
        &mut self,
        cx: &Ctx,
        target: ExprId,
        type_args: &[ast::TypeId],
    ) -> Option<TypeId> {
        let args: Vec<TypeId> = (type_args.iter())
            .map(|&ty| self.recorded_type(cx.unit, ty))
            .collect::<Option<_>>()?;
        let args = self.instantiation(cx, &args)?;
        let outline = self.outline;
        let t = match self.resolved(cx.unit, target)? {
            Resolved::Element(Element::Class(k)) => {
                let k = *k;
                if outline.classes[k.0 as usize].type_params.len() != args.len() {
                    return None;
                }
                self.type_of_class(k, args.to_vec())
            }
            Resolved::Element(Element::Typedef(td)) => {
                let data = &outline.typedefs[td.0 as usize];
                if data.type_params.len() != args.len() {
                    return None;
                }
                let map: HashMap<TypeParamId, TypeId> =
                    (data.type_params.iter().copied().zip(args.iter().copied())).collect();
                let t = crate::ops::substitute(data.target_type, &map, self.table);
                self.erase(t)
            }
            _ => return None,
        };
        (!crate::ops::mentions_free(self.table, t, &Default::default())).then_some(t)
    }

    /// The declaration of extension type `k`, when `the_name` (that of a constructor
    /// written in unit `u`) names its primary constructor.
    pub(super) fn extension_primary_of(
        &self,
        u: UnitId,
        k: ClassId,
        the_name: Option<SymbolId>,
    ) -> Option<&'a ast::ExtensionTypeDecl> {
        let d = self.program.class(k).decl?;
        let ast::DeclKind::ExtensionType(et) = &self.ast(d.unit).decl(d.decl).kind else {
            return None;
        };
        let written = the_name.filter(|n| self.interner.resolve(*n) != "new");
        // A private name is that of its library.
        if written.is_some_and(|n| self.interner.resolve(n).starts_with('_'))
            && self.program.class(k).library != self.program.unit(u).library
        {
            return None;
        }
        let key = written.or_else(|| self.interner.lookup(""));
        (et.constructor_key(self.interner) == key).then_some(et)
    }

    /// The arguments of the constant creation `e` that `InvalidConstant.genericError`
    /// gives a code of their own: none of a dot shorthand, which is no
    /// `InstanceCreationExpression`, and the named ones only after 3.6.
    fn mark_creation_arguments(&mut self, u: UnitId, e: ExprId, arguments: &ast::Arguments) {
        let a = self.ast(u);
        if let ExprKind::Call { target, .. } = &a.expr(e).kind
            && matches!(a.expr(*target).kind, ExprKind::DotShorthand { .. })
        {
            return;
        }
        let named_too = self.later_analyzer(u);
        for arg in arguments.args.iter() {
            if arg.name.is_none() || named_too {
                self.creation_args.insert((u, arg.value));
            }
        }
    }

    /// The constant creation `e`, with the keyword at `keyword`, through the primary
    /// constructor of the extension type `k`, which is `const` or not.
    fn extension_primary(
        &mut self,
        cx: &Ctx,
        e: ExprId,
        (k, const_): (ClassId, bool),
        arguments: &ast::Arguments,
        keyword: Option<Span>,
        in_const_args: bool,
    ) -> R {
        let u = cx.unit;
        if !const_ {
            let span = keyword.unwrap_or_else(|| self.span(u, e));
            let error = self.error(u, span, c::CONST_WITH_NON_CONST);
            return Constant::Invalid(Box::new(error));
        }
        self.mark_creation_arguments(u, e, arguments);
        let typ = self.the_static(u, e);
        let r = self.primary_value(cx, k, typ, arguments, in_const_args);
        self.format_constructor_error(u, e, r)
    }

    /// The object of type `typ` that the primary constructor of the extension type `k`
    /// creates: it is worth its representation, the only argument, which is checked as the
    /// argument of any constructor (`_checkParameters`).
    fn primary_value(
        &mut self,
        cx: &Ctx,
        k: ClassId,
        typ: TypeId,
        arguments: &ast::Arguments,
        in_const: bool,
    ) -> R {
        let u = cx.unit;
        let Some(arg) = arguments.args.iter().find(|x| x.name.is_none()) else {
            return Constant::Value(self.unknown(typ));
        };
        let expected = self.representation_of(k, typ);
        let v = match self.value_of(cx, arg.value, expected, in_const) {
            Constant::Value(v) => v,
            i => return i,
        };
        let at = ErrorAt {
            unit: u,
            span: self.span(u, arg.value),
        };
        let static_ = self.the_static(u, arg.value);
        self.checked_representation(v, expected, at, Some(static_))
    }

    /// The declared type of the representation of `typ`, an instance of the extension type
    /// `k`: that of the parameter of its primary constructor.
    fn representation_of(&mut self, k: ClassId, typ: TypeId) -> TypeId {
        let params = &self.outline.classes[k.0 as usize].type_params[..];
        let declared = (self.program.class(k).representation)
            .and_then(|v| self.outline.variables[v.0 as usize].declared_type);
        let args = match self.table.get(typ) {
            Type::ExtensionType { decl, args, .. } if *decl == k && args.len() == params.len() => {
                args.to_vec()
            }
            _ if params.is_empty() => Vec::new(),
            _ => return self.core.dynamic_,
        };
        match declared {
            Some(t) => {
                let map = params.iter().copied().zip(args).collect();
                crate::ops::substitute(t, &map, self.table)
            }
            None => self.core.dynamic_,
        }
    }

    /// The argument `v` of a primary constructor, checked as `_checkParameters` does: the
    /// object is worth it. `static_` is the type of its expression, at `at`.
    fn checked_representation(
        &mut self,
        v: Value,
        expected: TypeId,
        at: ErrorAt,
        static_: Option<TypeId>,
    ) -> R {
        if !self.matches_type(&v, expected) {
            let exception = static_.is_some_and(|t| self.assignable(t, expected));
            let mut e = self.error(at.unit, at.span, c::CONST_CONSTRUCTOR_PARAM_TYPE_MISMATCH);
            e.args = vec![
                self.format_without_alias(v.ty),
                self.format_without_alias(expected),
            ];
            e.exception = exception;
            return Constant::Invalid(Box::new(e));
        }
        Constant::Value(self.expected(v, expected))
    }

    /// The implicit instantiation of tear-off `e` (`typeArgumentTypes` of a
    /// `FunctionReference` without written arguments) with some argument that
    /// mentions a type parameter after the constructor's lexical environment
    /// (3.6.2 `evaluation.dart:862-876`): its error.
    fn instantiation_with_parameter(&mut self, cx: &Ctx, e: ExprId) -> Option<R> {
        let inferred: Option<Vec<TypeId>> = self
            .body
            .units
            .get(cx.unit.0 as usize)
            .and_then(|b| b.tearoff_instantiation(e))
            .map(|a| a.to_vec());
        let args = inferred?;
        if self.table.for_compile {
            return self.variable_left(cx, e, &args);
        }
        // Only an argument that is itself a type parameter goes through
        // `_lexicalTypeEnvironment` (`:866-871`); `List<U>` stays as it is.
        let left = args.iter().any(|&a| {
            let a = match (self.table.get(a), &cx.types) {
                (Type::TypeParameter { param, .. }, Some(m)) => m.get(param).copied().unwrap_or(a),
                _ => a,
            };
            self.mentions_parameter(a)
        });
        left.then(|| self.inv(cx.unit, e, c::CONST_WITH_TYPE_PARAMETERS_FUNCTION_TEAROFF))
    }

    /// For a compiler: the error of `e`, a constant that needs `types`, when one of them
    /// still names a type variable as a type of the run time, with the extension types
    /// erased and the type parameters of the constructor's environment replaced
    /// (`_evaluateDartType`, 3.14.5 `constant_evaluator.dart:5879-5900`). The variable that
    /// an alias or an extension type does not use is not in the type, and neither is the
    /// one that a function type declares itself.
    fn variable_left(&mut self, cx: &Ctx, e: ExprId, types: &[TypeId]) -> Option<R> {
        if !self.table.for_compile {
            return None;
        }
        let types = self.instantiation(cx, types)?;
        let left = (types.iter()).any(|&t| !crate::ops::is_closed(self.table, t));
        left.then(|| {
            let span = self.span(cx.unit, e);
            let mut error = self.error(cx.unit, span, c::CONST_TYPE_PARAMETER);
            error.at_the_node = true;
            Constant::Invalid(Box::new(error))
        })
    }

    /// [`Self::variable_left`] of the types `written` as the type arguments of `e`. The
    /// inferred ones of a constant have none.
    pub(super) fn written_variable(
        &mut self,
        cx: &Ctx,
        e: ExprId,
        written: &[ast::TypeId],
    ) -> Option<R> {
        let types = written.iter();
        let types = types.filter_map(|&ty| self.recorded_type(cx.unit, ty));
        let types: Vec<TypeId> = types.collect();
        self.variable_left(cx, e, &types)
    }

    /// [`Self::variable_left`] of the type arguments of the constant creation `e`, if it
    /// writes them: those of the class, after the alias that it may go through.
    fn variable_in_creation(&mut self, cx: &Ctx, e: ExprId) -> Option<R> {
        let a = self.ast(cx.unit);
        let instantiated = |x: ExprId| matches!(a.expr(x).kind, ExprKind::TypeArguments { .. });
        let written = match &a.expr(e).kind {
            ExprKind::InstanceCreation { ty, .. } => {
                matches!(&a.ty(*ty).kind, ast::TypeKind::Named { args, .. } if !args.is_empty())
            }
            ExprKind::Call { target, arguments } => {
                !arguments.type_args.is_empty()
                    || instantiated(*target)
                    || matches!(a.expr(*target).kind, ExprKind::Property { target, .. } if instantiated(target))
            }
            _ => false,
        };
        if !written {
            return None;
        }
        let args = match self.table.get(self.the_static(cx.unit, e)) {
            Type::Interface { args, .. } | Type::ExtensionType { args, .. } => args.to_vec(),
            _ => return None,
        };
        self.variable_left(cx, e, &args)
    }

    /// `_getConstantValue` of the element that `e` resolves to (`error_at` is the
    /// error node).
    fn constant_value(
        &mut self,
        cx: &Ctx,
        e: ExprId,
        error_at: ExprId,
        with_identifier: bool,
    ) -> R {
        let u = cx.unit;
        let res = self.denoted(u, e).map(Cow::into_owned);
        let _ = with_identifier;
        match res {
            Some(Resolved::Element(Element::Variable(v)))
            | Some(Resolved::Member {
                member: MemberRef::Variable(v),
                ..
            }) => {
                // A variable holding a generic function, implicitly instantiated:
                // the value first, then the arguments.
                let r = self.variable_reference_value(cx, error_at, v);
                if matches!(r, Constant::Value(_))
                    && let Some(error) = self.instantiation_with_parameter(cx, e)
                {
                    return error;
                }
                return r;
            }
            // An extension static cited by its simple name (the `foo` of
            // `@A(foo)` in a member of the extension) is a static
            // `ExecutableElement` like a class's: the value is the function
            // (`_getConstantValue`, 3.6.2 `evaluation.dart`).
            Some(Resolved::Element(Element::Function(f)))
            | Some(Resolved::Member {
                member: MemberRef::Function(f),
                ..
            })
            | Some(Resolved::ExtensionMember { member: f, .. }) => {
                let fe = self.program.function(f);
                if let Some(k) = super::enum_values_owner(self.program, fe) {
                    return self.enum_values(u, error_at, k);
                }
                if fe.kind == FunctionKind::ImplicitAccessor
                    && let Some(v) = fe.variable
                {
                    return self.variable_reference_value(cx, error_at, v);
                }
                let the_static_ = fe.class.is_none() && fe.extension.is_none() || fe.static_;
                if the_static_ && matches!(fe.kind, FunctionKind::Function | FunctionKind::Operator)
                {
                    // Implicit instantiation of the generic tear-off
                    // (`visitFunctionReference` without written arguments, 3.6.2
                    // `evaluation.dart:862-876`): an inferred argument that mentions a
                    // type parameter (after the constructor's lexical environment) is
                    // `CONST_WITH_TYPE_PARAMETERS_FUNCTION_TEAROFF`.
                    if let Some(error) = self.instantiation_with_parameter(cx, e) {
                        return error;
                    }
                    let t = self
                        .outline
                        .functions
                        .get(f.0 as usize)
                        .map(|d| d.signature)
                        .unwrap_or(self.core.dynamic_);
                    let t = if self.inferred_(u) {
                        self.the_static(u, e)
                    } else {
                        t
                    };
                    // `_instantiateFunctionType` (`evaluation.dart:1939-1959`):
                    // the instantiated type goes through the constructor's substitution.
                    let t = match &cx.types {
                        Some(m) => crate::ops::substitute(t, m, self.table),
                        None => t,
                    };
                    return Constant::Value(self.value(
                        t,
                        InstanceState::Function {
                            element: Function::Element(f),
                            args: None,
                            alias: None,
                        },
                    ));
                }
            }
            Some(Resolved::Constructor(f)) => {
                return self.constructor_reference(cx, e, Function::Element(f));
            }
            Some(Resolved::ForwardedConstructor {
                application,
                constructor,
            }) => {
                let element = Function::Forwarded {
                    application,
                    constructor,
                };
                return self.constructor_reference(cx, e, element);
            }
            Some(Resolved::Element(Element::Class(k))) => {
                // A raw class takes the default types, as for the CFE and the analyzer 3.14;
                // the analyzer 3.6.2 took `dynamic` and refused `{N: 1, M: 2}` of two
                // extension types over lists.
                let params = self.outline.classes[k.0 as usize].type_params.to_vec();
                let args = self.default_types(&params, None);
                let t = self.type_of_class(k, args);
                return Constant::Value(Value::new(self.core.type_, InstanceState::Type(Some(t))));
            }
            // The aliased type, with each type parameter replaced by its default
            // type; the analyzer takes the written bound as it is, or `dynamic`
            // (3.6.2 `evaluation.dart:1826-1837`): `Cint` of
            // `typedef Cint = C<int>` is `C<int>`, a key distinct from `F` of
            // `typedef F = T Function<T>()`.
            Some(Resolved::Element(Element::Typedef(td))) => {
                let data = &self.outline.typedefs[td.0 as usize];
                let target = data.target_type;
                let params = data.type_params.to_vec();
                let map: HashMap<TypeParamId, TypeId> = if self.table.for_compile {
                    let args = self.default_types(&params, Some(target));
                    params.into_iter().zip(args).collect()
                } else {
                    params
                        .into_iter()
                        .map(|p| {
                            let d = self.table.param(p);
                            let arg = if d.explicit {
                                d.bound
                            } else {
                                self.core.dynamic_
                            };
                            (p, arg)
                        })
                        .collect()
                };
                let t = crate::ops::substitute(target, &map, self.table);
                let t = self.erase(t);
                return Constant::Value(Value::new(self.core.type_, InstanceState::Type(Some(t))));
            }
            Some(Resolved::TypeParameter(tp)) => {
                if let Some(t) = cx.types.as_ref().and_then(|m| m.get(&tp)) {
                    let t = *t;
                    return Constant::Value(Value::new(
                        self.core.type_,
                        InstanceState::Type(Some(t)),
                    ));
                }
                let span = self.span(u, error_at);
                let mut error = self.error(u, span, c::CONST_TYPE_PARAMETER);
                error.at_the_node = self.table.for_compile;
                return Constant::Invalid(Box::new(error));
            }
            Some(Resolved::Local(_)) => {
                if let Some(r) = self.local_value(cx, e, error_at) {
                    return r;
                }
            }
            // A read before the declaration (`const x = [x]`): the analyzer
            // binds the name to the local ahead (`REFERENCED_BEFORE_DECLARATION`),
            // and the constant in the cycle is the silenced invalid one.
            None if self
                .body
                .units
                .get(u.0 as usize)
                .and_then(|b| b.local_declaration(e))
                .is_some() =>
            {
                if let Some(r) = self.local_value(cx, e, error_at) {
                    return r;
                }
            }
            _ => {}
        }
        // `dynamic`/`Never`/`void` as type literals.
        if res.is_none()
            && let Some(t) = self.core_type_literal(u, e)
        {
            return Constant::Value(Value::new(self.core.type_, InstanceState::Type(Some(t))));
        }
        if !self.inferred_(u) {
            let t = self.the_static(u, e);
            let mut value = self.unknown(t);
            value.unread = true;
            return Constant::Value(value);
        }
        if self.invalid_type(u, e) {
            return self.generic(u, error_at, true);
        }
        self.generic(u, error_at, false)
    }

    /// The enum `k` as `k.values` has it, `List<k>`: instantiated to bounds.
    fn raw_enum(&mut self, k: ClassId) -> TypeId {
        let list = self
            .interner
            .lookup("values")
            .and_then(|s| self.program.class(k).static_members.get(&s))
            .map(|f| self.outline.functions[f.0 as usize].return_type);
        match list.map(|t| self.table.get(t)) {
            Some(Type::Interface { args, .. }) if args.len() == 1 => args[0],
            _ => self.core.dynamic_,
        }
    }

    /// The value of `E.values`: `List<E>` with the value of each constant, in
    /// order; an invalid constant invalidates the list (without its own
    /// report).
    fn enum_values(&mut self, u: UnitId, error_at: ExprId, k: ClassId) -> R {
        let list = match self.replay {
            Some(_) => Some(self.replayed_values(k)),
            None => self.enum_list(k),
        };
        match list {
            // An invalid constant (in a cycle with `values` itself, `e1(values)`):
            // `values` becomes invalid like a `const` variable with an invalid
            // result, silenced (`avoidReporting`, `evaluation.dart:1867-1878`).
            Some(Constant::Invalid(_)) => {
                let mut i = self.error(u, self.span(u, error_at), c::INVALID_CONSTANT);
                i.unresolved = true;
                i.avoid_report = true;
                Constant::Invalid(Box::new(i))
            }
            Some(list) => list,
            None => self.generic(u, error_at, true),
        }
    }

    /// The constants of the enum `k`, or the error of one of them; `None` when one is being
    /// computed.
    pub(super) fn enum_list(&mut self, k: ClassId) -> Option<Constant> {
        let element = self.raw_enum(k);
        let element = self.erase(element);
        let typ = self.interface(self.core.list_class, vec![element]);
        let mut list = Vec::new();
        for v in self.program.class(k).enum_constants.clone() {
            match self.variable_value(v)? {
                Constant::Value(x) => list.push(x),
                i => return Some(i),
            }
        }
        Some(Constant::Value(self.value(
            typ,
            InstanceState::List {
                element,
                elements: Rc::new(list),
                unknown: false,
            },
        )))
    }

    /// Reference to a top-level or static variable: its value, if it is
    /// `const`; otherwise the generic error at the node.
    fn variable_reference_value(&mut self, cx: &Ctx, error_at: ExprId, v: VariableId) -> R {
        let u = cx.unit;
        let var = self.program.variable(v);
        if var.const_ {
            return match self.variable_value(v) {
                Some(Constant::Value(x)) => Constant::Value(x),
                Some(Constant::Invalid(_)) => {
                    let mut i = self.error(u, self.span(u, error_at), c::INVALID_CONSTANT);
                    i.unresolved = true;
                    i.avoid_report = true;
                    Constant::Invalid(Box::new(i))
                }
                None => self.generic(u, error_at, true),
            };
        }
        if self.invalid_type(u, error_at) {
            return self.generic(u, error_at, true);
        }
        self.generic(u, error_at, false)
    }

    /// `ElementAnnotation.computeConstantValue` of annotation `m`, written in
    /// unit `u`: the constructor invocation (`@C(…)`, `@C.n(…)`, `@p.C(…)`,
    /// `@p.C.n(…)`, with the type arguments that inference recorded for the
    /// argument list) or the variable read (`@x`, `@p.x`, `@C.x`). `None` when it
    /// does not resolve or is not constant. Constructor aliases retain their
    /// target class and explicit type substitution; an unavailable generic
    /// alias instantiation remains unknown.
    pub fn evaluate_annotation(&mut self, u: UnitId, m: &ast::Annotation) -> Option<Value> {
        match self.annotation_result(u, m)? {
            Constant::Value(v) => Some(v),
            Constant::Invalid(_) => None,
        }
    }

    /// [`Engine::evaluate_annotation`], with the error.
    pub(super) fn annotation_result(&mut self, u: UnitId, m: &ast::Annotation) -> Option<Constant> {
        let lib = self.program.unit(u).library;
        if let Some(offset) = self
            .body
            .units
            .get(u.0 as usize)
            .and_then(|b| b.metadata_local_declarations.get(&m.span.start))
            .copied()
        {
            if m.name.len() != 1 || m.arguments.is_some() {
                return None;
            }
            let declared = self.declared_constant(u, offset)?;
            return Some(self.declared_local_value(u, lib, declared));
        }
        // A static constant of the class that the annotated member is in.
        let units = &self.body.units;
        let constants = units
            .get(u.0 as usize)
            .map(|b| &b.metadata_member_constants);
        if let Some(&v) = constants.and_then(|c| c.get(&m.span.start)) {
            return self.variable_value(v);
        }
        let cx = Ctx::simple(u, lib);
        let names: Vec<SymbolId> = m.name.iter().map(|n| n.sym).collect();
        let (tgt, mem) = match names.as_slice() {
            [c] => (
                self.program.lookup_in_unit(u, *c).and_then(|b| b.getter),
                None,
            ),
            [a, b] => match self.program.lookup_in_unit(u, *a).and_then(|x| x.getter) {
                Some(el @ (Element::Class(_) | Element::Typedef(_) | Element::Extension(_))) => {
                    (Some(el), Some(*b))
                }
                _ => (
                    self.program
                        .lookup_prefixed_in_unit(u, *a, *b)
                        .and_then(|x| x.getter),
                    None,
                ),
            },
            [p, c, n] => (
                self.program
                    .lookup_prefixed_in_unit(u, *p, *c)
                    .and_then(|x| x.getter),
                Some(*n),
            ),
            _ => (None, None),
        };
        // A constructor alias denotes the target class with the alias's type
        // substitution, rather than a class whose name happens to match it.
        let (target, alias_type) = match (tgt?, &m.arguments) {
            (Element::Typedef(td), Some(_)) => {
                let alias = &self.outline.typedefs[td.0 as usize];
                let explicit = m
                    .type_args
                    .iter()
                    .map(|node| {
                        self.body
                            .units
                            .get(u.0 as usize)?
                            .annotation_types
                            .get(node)
                            .copied()
                    })
                    .collect::<Option<Vec<_>>>()?;
                let typ = if explicit.len() == alias.type_params.len() {
                    let map = alias.type_params.iter().copied().zip(explicit).collect();
                    crate::ops::substitute(alias.target_type, &map, self.table)
                } else {
                    // Omitted arguments: inference records those of the class. Without
                    // a record, do not invent an instantiation.
                    let class = self.class_created_by_alias(alias.target_type)?;
                    let body = self.body.units.get(u.0 as usize)?;
                    let args = body.instantiation(m.arguments.as_ref()?.span.start)?;
                    let n = self.program.class(class).type_params.len();
                    if !explicit.is_empty() || args.len() != n {
                        return None;
                    }
                    let args = args.to_vec();
                    self.created_type(class, args)
                };
                (Element::Class(self.class_created_by_alias(typ)?), Some(typ))
            }
            // A static constant of the class that the alias names.
            (Element::Typedef(td), None) => {
                let target = self.outline.typedefs[td.0 as usize].target_type;
                match self.table.get(target) {
                    Type::Interface { class, .. } | Type::ExtensionType { decl: class, .. } => {
                        (Element::Class(*class), None)
                    }
                    _ => return None,
                }
            }
            (target, _) => (target, None),
        };
        match (target, &m.arguments) {
            (Element::Class(c), Some(args)) => {
                let n = self.program.class(c).type_params.len();
                let args_list: Vec<TypeId> = match self
                    .body
                    .units
                    .get(u.0 as usize)
                    .and_then(|b| b.instantiation(args.span.start))
                {
                    Some(v) if v.len() == n => v.to_vec(),
                    _ => vec![self.core.dynamic_; n],
                };
                let typ = alias_type.unwrap_or_else(|| self.created_type(c, args_list));
                // The primary constructor of an extension type is not an element. The
                // analyzer does not infer the annotation that calls it.
                if self.table.for_compile
                    && let Some(primary) = self.extension_primary_of(u, c, mem)
                {
                    if !primary.const_ {
                        return None;
                    }
                    let r = self.primary_value(&cx, c, typ, args, true);
                    return Some(self.error_of_creation(u, m.span, r));
                }
                let the_key = mem
                    .filter(|name| self.interner.resolve(*name) != "new")
                    .or_else(|| self.interner.lookup(""))?;
                let (f, _) = self.program.constructor_or_forwarded(c, the_key)?;
                let error = ErrorAt {
                    unit: u,
                    span: m.span,
                };
                let arguments = CallArguments::Ast(args);
                let r = self.evaluate_call(&cx, error, (f, typ), &arguments, None, true);
                Some(self.error_of_creation(u, m.span, r))
            }
            (Element::Class(c), None) => {
                let v = super::static_variable(self.program, c, mem?)?;
                self.variable_value(v)
            }
            (Element::Extension(x), None) => {
                let name = mem?;
                let v = self.program.extension(x).fields.iter().copied().find(|v| {
                    let v = self.program.variable(*v);
                    v.name == name && v.static_
                })?;
                self.variable_value(v)
            }
            (Element::Variable(v), None) => self.variable_value(v),
            (Element::Function(g), None) => {
                // Reading a top-level variable through the synthetic getter.
                let v = self.program.function(g).variable?;
                self.variable_value(v)
            }
            _ => None,
        }
    }

    /// The class or extension type that an annotation creates through an alias of `t`.
    /// The analyzer has no value for the one of an extension type.
    fn class_created_by_alias(&self, t: TypeId) -> Option<ClassId> {
        match self.table.get(t) {
            Type::Interface {
                class,
                nullable: false,
                ..
            } => Some(*class),
            Type::ExtensionType {
                decl,
                nullable: false,
                ..
            } if self.table.for_compile => Some(*decl),
            _ => None,
        }
    }

    /// The value of a variable with a constant initializer (`const`, or an
    /// instance `final` in a class with a `const` generative constructor),
    /// computed once. `None` while it is being computed (cycle).
    /// The `_IsSerializableNodeVisitor` over `init`: some node of the subtree is
    /// a `ForElement`, `FunctionExpression`, `PatternAssignment` or
    /// `SwitchExpression`. The nodes of an expression are created before it, in
    /// contiguous ids and within its range.
    fn not_serializable(&self, u: UnitId, init: ExprId) -> bool {
        fn has_for(el: &ast::CollectionElement) -> bool {
            match el {
                ast::CollectionElement::For { .. } | ast::CollectionElement::ForIn { .. } => true,
                ast::CollectionElement::If { then, else_, .. } => {
                    has_for(then) || else_.as_deref().is_some_and(has_for)
                }
                _ => false,
            }
        }
        let a = self.ast(u);
        let sp = a.expr(init).span;
        let mut i = init.0 as usize + 1;
        while i > 0 {
            i -= 1;
            let x = &a.exprs[i];
            if x.span.start < sp.start || x.span.end > sp.end {
                break;
            }
            let bad = match &x.kind {
                ExprKind::FunctionExpression(_)
                | ExprKind::PatternAssign { .. }
                | ExprKind::Switch { .. } => true,
                ExprKind::List { elements, .. } | ExprKind::SetOrMap { elements, .. } => {
                    elements.iter().any(has_for)
                }
                _ => false,
            };
            if bad {
                return true;
            }
        }
        false
    }

    pub fn variable_value(&mut self, v: VariableId) -> Option<Constant> {
        if self.replay.is_some() {
            return self.replayed_variable(v);
        }
        self.value_of_variable(v)
    }

    /// The value of `v` that is kept: `None` without one, `Some(None)` while it is being
    /// computed.
    pub(super) fn kept_variable(&self, v: VariableId) -> Option<Option<&Constant>> {
        self.vars.get(&v).map(|state| match state {
            VarState::InProgress => None,
            VarState::Ready(r) => Some(r),
        })
    }

    pub(super) fn forget_variable(&mut self, v: VariableId) {
        self.vars.remove(&v);
    }

    pub(super) fn keep_variable(&mut self, v: VariableId, value: Constant) {
        self.vars.insert(v, VarState::Ready(value));
    }

    /// A compiler looks only at the value of the instance fields of `k`, an enum: they have
    /// to be written as constants only since the SDK 3.14, and with a constructor written.
    pub(super) fn fields_of_any_form(&self, k: ClassId) -> bool {
        let since_3_14 = dartforge_frontend::LanguageVersion::DART_3_14;
        self.table.for_compile
            && self.program.class(k).kind == ClassKind::Enum
            && !(self.program.platform_since(since_3_14)
                && self.program.has_generative_constructor(k))
    }

    /// The initializer of `v` is one of [`Self::fields_of_any_form`].
    fn of_any_form(&self, v: VariableId) -> bool {
        let var = self.program.variable(v);
        let of_object = matches!(var.node, VariableRef::Field { .. }) && !var.static_;
        of_object && var.class.is_some_and(|k| self.fields_of_any_form(k))
    }

    /// [`Self::variable_value`], without a look at the cycles of a replay.
    pub(super) fn value_of_variable(&mut self, v: VariableId) -> Option<Constant> {
        match self.vars.get(&v) {
            Some(VarState::Ready(r)) => return Some(r.clone()),
            Some(VarState::InProgress) => {
                if let Some(p) = self.vars_stack.iter().position(|x| *x == v) {
                    let cycle: Vec<VariableId> = self.vars_stack[p..].to_vec();
                    self.cyclic.extend(cycle);
                }
                return None;
            }
            None => {}
        }
        // The component of the dependency graph that the variable belongs to
        // has a cycle (`generateCycleError`): the stored result is the
        // invalid one at its name, and whoever reads it gets a silenced invalid.
        if self.graph.variables_in_cycle.contains(&v) {
            // Also the enum constant: the error at its name.
            let unit_id = match self.program.variable(v).node {
                VariableRef::TopLevel { unit, .. }
                | VariableRef::Field { unit, .. }
                | VariableRef::EnumConstant { unit, .. } => Some(unit),
                _ => None,
            };
            if let (Some(unit_id), Some(the_name)) = (unit_id, self.variable_name_span(v)) {
                let r = Constant::Invalid(Box::new(self.error(
                    unit_id,
                    the_name,
                    c::RECURSIVE_COMPILE_TIME_CONSTANT,
                )));
                self.vars.insert(v, VarState::Ready(r.clone()));
                return Some(r);
            }
        }
        let var = self.program.variable(v);
        let lib = var.library;
        let var_type = self.outline.variables[v.0 as usize]
            .declared_type
            .or(self.outline.variables[v.0 as usize].inferred);
        let var_type = var_type.unwrap_or(self.core.dynamic_);
        let (unit_id, initial) = match var.node {
            VariableRef::TopLevel { unit, decl, index } => match &self.ast(unit).decl(decl).kind {
                ast::DeclKind::Variables(l) => {
                    (unit, l.variables.get(index).and_then(|x| x.initializer))
                }
                _ => (unit, None),
            },
            VariableRef::Field {
                unit,
                member,
                index,
            } => match &self.ast(unit).member(member).kind {
                ast::MemberKind::Field(l) => {
                    (unit, l.variables.get(index).and_then(|x| x.initializer))
                }
                _ => (unit, None),
            },
            VariableRef::EnumConstant { unit, decl, index } => {
                self.vars.insert(v, VarState::InProgress);
                self.vars_stack.push(v);
                let r = self.enum_value(v, unit, decl, index);
                self.vars_stack.pop();
                self.vars.insert(v, VarState::Ready(r.clone()));
                return Some(r);
            }
            _ => return Some(Constant::Value(self.unknown(var_type))),
        };
        let Some(init) = initial else {
            let r = Constant::Value(self.unknown(var_type));
            return Some(r);
        };
        if !self.the_inferred.contains(&lib) {
            // What is no literal is not known, but is the same constant as itself.
            let (const_, of_sdk) = (var.const_, self.program.library(lib).is_sdk);
            self.vars.insert(v, VarState::InProgress);
            self.vars_stack.push(v);
            let literal = (const_ && of_sdk)
                .then(|| self.literal_value(v, unit_id, init))
                .flatten();
            self.vars_stack.pop();
            let mut x = match literal {
                Some(x) if var_type == self.core.double => match x.state {
                    InstanceState::Int(Some(i)) => {
                        Value::new(var_type, InstanceState::Double(Some(i as f64)))
                    }
                    _ => x,
                },
                Some(x) => x,
                None => self.unknown(var_type),
            };
            x.variable = const_.then_some(v);
            x.of_sdk = of_sdk;
            x.unread = x.state.unknown();
            let r = Constant::Value(x);
            self.vars.insert(v, VarState::Ready(r.clone()));
            return Some(r);
        }
        // `DetachNodes._detachConstVariable` (3.6.2 `summary2/detach_nodes.dart:103-115`,
        // `replaceNotSerializableNode` at `:18-51`): the initializer of a top-level
        // or field constant that has a collection `for`, a function expression, a
        // pattern assignment or a `switch` expression becomes a synthetic
        // identifier; the `evaluationResult` is invalid, at the initializer.
        if !self.table.for_compile && self.not_serializable(unit_id, init) {
            let r = Constant::Invalid(Box::new(self.error(
                unit_id,
                self.span(unit_id, init),
                c::INVALID_CONSTANT,
            )));
            self.vars.insert(v, VarState::Ready(r.clone()));
            return Some(r);
        }
        self.vars.insert(v, VarState::InProgress);
        self.vars_stack.push(v);
        let cx = Ctx {
            of_pattern: self.of_any_form(v),
            ..Ctx::simple(unit_id, lib)
        };
        let const_ = self.program.variable(v).const_;
        let saved = std::mem::take(&mut self.creation_args);
        let unknown_values = self.unknown_values;
        let mut r = self.evaluate(&cx, init, const_);
        if const_ {
            self.unknown_values = unknown_values;
        }
        self.creation_args = saved;
        self.vars_stack.pop();
        if let Constant::Value(x) = &r
            && const_
        {
            if self.matches_type(x, var_type) {
                r = Constant::Value(self.expected(x.clone(), var_type));
            } else {
                let static_ = self.the_static(unit_id, init);
                if self.assignable(static_, var_type) {
                    let mut i =
                        self.error(unit_id, self.span(unit_id, init), c::VARIABLE_TYPE_MISMATCH);
                    i.args = vec![self.format(x.ty), self.format(var_type)];
                    r = Constant::Invalid(Box::new(i));
                }
            }
        }
        if let Constant::Value(x) = &mut r
            && const_
            // An unknown value keeps the constant that it came from.
            && !(x.state.unknown() && x.variable.is_some())
        {
            x.variable = Some(v);
        }
        if self.cyclic.contains(&v) {
            let the_name = self
                .variable_name_span(v)
                .unwrap_or(Span { start: 0, end: 0 });
            r = Constant::Invalid(Box::new(self.error(
                unit_id,
                the_name,
                c::RECURSIVE_COMPILE_TIME_CONSTANT,
            )));
        }
        self.vars.insert(v, VarState::Ready(r.clone()));
        Some(r)
    }

    /// The value of `e`, written in the constant `v` of a library of the SDK that was
    /// not inferred, when its text alone says it: a literal, an operation on them, or
    /// another constant like that (`double.infinity`, `math.pi`,
    /// `Duration.secondsPerHour`).
    fn literal_value(&mut self, v: VariableId, u: UnitId, e: ExprId) -> Option<Value> {
        let text = |span: &Span| &self.program.unit(u).source[span.start..span.end];
        let value = match &self.ast(u).expr(e).kind {
            ExprKind::Int(span) => self.number(self.integer(text(span))),
            ExprKind::Double(span) => {
                let d = crate::constant::real_literal(text(span))?;
                Value::new(self.core.double, InstanceState::Double(Some(d)))
            }
            ExprKind::Bool(b) => Value::bool_(self.core, Some(*b)),
            ExprKind::String(lit) => {
                let units: Vec<u16> = lit.constant_value()?.code_units().collect();
                Value::new(self.core.string, InstanceState::Str(Some(units.into())))
            }
            ExprKind::Parenthesized(x) => self.literal_value(v, u, *x)?,
            ExprKind::Unary {
                op: UnaryOp::Neg,
                operand,
            } => {
                let x = self.literal_value(v, u, *operand)?;
                match x.state.js_unary(UnaryOp::Neg) {
                    Some(s) if self.table.web_target => self.number(s),
                    _ => Value::new(x.ty, x.state.negate().ok()?),
                }
            }
            ExprKind::Binary { op, left, right } => {
                let l = self.literal_value(v, u, *left)?;
                let r = self.literal_value(v, u, *right)?;
                let lib = self.program.unit(u).library;
                self.operation(lib, *op, &l, &r)?.ok()?
            }
            ExprKind::Identifier(name) => {
                let program = self.program;
                let of_class = (program.variable(v).class.iter())
                    .flat_map(|&c| &program.class(c).fields)
                    .copied()
                    .find(|&f| program.variable(f).name == name.sym);
                let found = match of_class {
                    Some(f) => f,
                    None => match program.lookup_in_unit(u, name.sym)?.getter? {
                        Element::Variable(f) => f,
                        Element::Function(f) => program.function(f).variable?,
                        _ => return None,
                    },
                };
                let constant = program.variable(found).const_;
                match constant.then(|| self.variable_value(found))?? {
                    Constant::Value(x) => x,
                    Constant::Invalid(_) => return None,
                }
            }
            _ => return None,
        };
        (!value.state.unknown()).then_some(value)
    }

    pub fn variable_name_span(&self, v: VariableId) -> Option<Span> {
        match self.program.variable(v).node {
            VariableRef::TopLevel { unit, decl, index } => match &self.ast(unit).decl(decl).kind {
                ast::DeclKind::Variables(l) => l.variables.get(index).map(|x| x.name.span),
                _ => None,
            },
            VariableRef::Field {
                unit,
                member,
                index,
            } => match &self.ast(unit).member(member).kind {
                ast::MemberKind::Field(l) => l.variables.get(index).map(|x| x.name.span),
                _ => None,
            },
            VariableRef::EnumConstant { unit, decl, index } => {
                match &self.ast(unit).decl(decl).kind {
                    ast::DeclKind::Enum(en) => en.constants.get(index).map(|x| x.name.span),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// An enum constant: the object with `index` and `_name`.
    fn enum_value(
        &mut self,
        v: VariableId,
        unit: UnitId,
        decl: ast::DeclId,
        index: usize,
    ) -> Constant {
        let Some(k) = self.program.variable(v).class else {
            return Constant::Value(Value::new(
                self.core.dynamic_,
                InstanceState::Generic {
                    fields: Rc::new(Vec::new()),
                    unknown: true,
                },
            ));
        };
        // The constant's type (the written instantiation, `a<int>()`, the inferred
        // one, or the bounds), like the analyzer's `DartObject`.
        let vd = &self.outline.variables[v.0 as usize];
        let typ = match vd.declared_type.or(vd.inferred) {
            Some(t) => t,
            None => {
                let inferred = match &self.ast(unit).decl(decl).kind {
                    ast::DeclKind::Enum(en) => en.constants.get(index),
                    _ => None,
                }
                .and_then(|value| {
                    self.body
                        .units
                        .get(unit.0 as usize)?
                        .instantiation(value.arguments_start())
                });
                match inferred {
                    Some(args) => self.table.intern(Type::Interface {
                        class: k,
                        args: args.into(),
                        nullable: false,
                    }),
                    None => self.raw_enum(k),
                }
            }
        };
        let the_name = self.interner.resolve(self.program.variable(v).name);
        let mut the_fields = vec![
            (
                Field::Index,
                Value::new(self.core.int, InstanceState::Int(Some(index as i64))),
            ),
            (
                Field::EnumName,
                Value::new(
                    self.core.string,
                    InstanceState::Str(Some(the_text(the_name))),
                ),
            ),
        ];
        // The constant's initializer is the creation `E.the_name(args)` with the
        // constant's declaration as the error node (`_errorNodes`,
        // `evaluation.dart:39-61`); the evaluation exception becomes
        // `CONST_EVAL_THROWS_EXCEPTION` on it (`:350-376`).
        let lib = self.program.class(k).library;
        if self.the_inferred.contains(&lib)
            && let ast::DeclKind::Enum(en) = &self.ast(unit).decl(decl).kind
            && let Some(cst) = en.constants.get(index)
        {
            let the_key = match cst.constructor {
                Some(n) if self.interner.resolve(n.sym) != "new" => Some(n.sym),
                _ => self.interner.lookup(""),
            };
            // The primary (3.13) in a library without the feature: the 3.13.4 oracle
            // does not evaluate it.
            let primary_disabled = |f: FunctionElementId| {
                matches!(self.program.function(f).node, FunctionRef::Constructor { member, .. } if en.primary_constructor == Some(member))
                    && !self
                        .program
                        .library(lib)
                        .features
                        .has(dartforge_frontend::Feature::PrimaryConstructors)
            };
            let written = the_key.and_then(|c| self.program.class(k).constructors.get(&c));
            let written = written.copied();
            let span = Span {
                start: cst.name.span.start,
                end: cst.span.end,
            };
            let error = ErrorAt { unit, span };
            let mut object = None;
            if let Some(f) = written
                && !primary_disabled(f)
            {
                let cx = Ctx::simple(unit, lib);
                let empty = CallArguments::Values {
                    positional: Vec::new(),
                    named: Vec::new(),
                };
                object = Some(match &cst.arguments {
                    Some(a) => {
                        self.evaluate_call(&cx, error, (f, typ), &CallArguments::Ast(a), None, true)
                    }
                    None => self.evaluate_call(&cx, error, (f, typ), &empty, None, true),
                });
            } else if self.table.for_compile
                && written.is_none()
                && the_key == self.interner.lookup("")
                && !self.program.has_generative_constructor(k)
            {
                // TODO(FE172): the analyzer evaluates these fields too.
                let environment = self.enter_implicit_constructor(k);
                object = Some(self.implicit_enum_object(error, k, typ));
                self.leave_environment(environment);
            }
            if let Some(object) = object {
                match object {
                    Constant::Invalid(i) if i.exception => {
                        let mut n = self.error(unit, span, c::CONST_EVAL_THROWS_EXCEPTION);
                        n.avoid_report = i.avoid_report;
                        let msg = dartforge_diagnostics::Diagnostic::with_code(
                            i.code,
                            i.span,
                            i.args.iter().map(|s| s.as_str()),
                        )
                        .message;
                        let defining = self
                            .program
                            .library(self.program.unit(unit).library)
                            .units
                            .first()
                            .copied()
                            .unwrap_or(unit);
                        n.context = i.context.clone();
                        n.context.push((
                            defining,
                            i.span,
                            format!("The exception is '{msg}' and occurs here."),
                        ));
                        return Constant::Invalid(Box::new(n));
                    }
                    Constant::Invalid(i) => return Constant::Invalid(i),
                    Constant::Value(x) => {
                        if let InstanceState::Generic { fields: c2, .. } = &x.state {
                            for par in c2.iter() {
                                if !matches!(par.0, Field::Index | Field::EnumName) {
                                    the_fields.push(par.clone());
                                }
                            }
                        }
                    }
                }
            }
        }
        Constant::Value(Value {
            ty: typ,
            state: InstanceState::Generic {
                fields: Rc::new(the_fields),
                unknown: false,
            },
            variable: Some(v),
            of_sdk: false,
            unread: false,
        })
    }

    /// Local constant: the declaration by the name's offset.
    fn local_value(&mut self, cx: &Ctx, e: ExprId, error_at: ExprId) -> Option<R> {
        let u = cx.unit;
        let offset = self.body.units.get(u.0 as usize)?.local_declaration(e)?;
        // A local that is not `const`: the generic error.
        let declared = self.declared_constant(u, offset)?;
        if self.replay.is_none()
            && let Some(r) = self.locals.get(&(u, offset))
        {
            return Some(match r {
                Some(Constant::Value(v)) => Constant::Value(v.clone()),
                Some(Constant::Invalid(_)) => {
                    let mut x = self.error(u, self.span(u, error_at), c::INVALID_CONSTANT);
                    x.unresolved = true;
                    x.avoid_report = true;
                    Constant::Invalid(Box::new(x))
                }
                None => self.generic(u, error_at, true),
            });
        }
        let r = self.declared_local_value(u, cx.lib, declared);
        Some(match r {
            Constant::Value(v) => Constant::Value(v),
            Constant::Invalid(_) => {
                let mut x = self.error(u, self.span(u, error_at), c::INVALID_CONSTANT);
                x.unresolved = true;
                x.avoid_report = true;
                Constant::Invalid(Box::new(x))
            }
        })
    }

    /// The value of a local constant (cached).
    pub fn declared_local_value(
        &mut self,
        u: UnitId,
        lib: LibraryId,
        declared: LocalConstant,
    ) -> Constant {
        let offset = declared.name.start;
        if self.replay.is_none()
            && let Some(Some(r)) = self.locals.get(&(u, offset))
        {
            return r.clone();
        }
        if self.graph.locals_in_cycle.contains(&(u, offset)) {
            let r = Constant::Invalid(Box::new(self.error(
                u,
                declared.name,
                c::RECURSIVE_COMPILE_TIME_CONSTANT,
            )));
            self.locals.insert((u, offset), Some(r.clone()));
            return r;
        }
        let Some(init) = declared.initializer else {
            return Constant::Value(Value::null(self.core));
        };
        self.locals.insert((u, offset), None);
        let cx = Ctx::simple(u, lib);
        let saved = std::mem::take(&mut self.creation_args);
        let unknown_values = self.unknown_values;
        let mut r = self.evaluate(&cx, init, true);
        self.unknown_values = unknown_values;
        self.creation_args = saved;
        if let Constant::Value(x) = &r {
            let typ = self.body.units[u.0 as usize]
                .local_type(offset)
                .unwrap_or(self.core.dynamic_);
            if self.matches_type(x, typ) {
                r = Constant::Value(self.expected(x.clone(), typ));
            } else {
                let static_ = self.the_static(u, init);
                if self.assignable(static_, typ) {
                    let mut i = self.error(u, self.span(u, init), c::VARIABLE_TYPE_MISMATCH);
                    i.args = vec![self.format(x.ty), self.format(typ)];
                    r = Constant::Invalid(Box::new(i));
                }
            }
        }
        self.locals.insert((u, offset), Some(r.clone()));
        r
    }

    /// The local read by `e` is a formal parameter.
    pub fn parameter_local(&self, u: UnitId, e: ExprId) -> bool {
        let Some(offset) = self
            .body
            .units
            .get(u.0 as usize)
            .and_then(|b| b.local_declaration(e))
        else {
            return false;
        };
        // The parameter names of a unit, computed on the first question (an
        // engine is made per verifier and library; walking every inferred unit
        // up front made that quadratic).
        if !self.inferred_(u) {
            return false;
        }
        let mut cache = self.parameters.borrow_mut();
        cache
            .entry(u)
            .or_insert_with(|| parameter_offsets(&self.program.unit(u).ast))
            .contains(&offset)
    }

    /// The local read by `e` is a constant (`const`).
    pub fn constant_local(&self, u: UnitId, e: ExprId) -> bool {
        let Some(offset) = self
            .body
            .units
            .get(u.0 as usize)
            .and_then(|b| b.local_declaration(e))
        else {
            return false;
        };
        self.declared_constant(u, offset).is_some()
    }

    /// The local constant of unit `u` whose name is at `offset`.
    pub(super) fn declared_constant(&self, u: UnitId, offset: usize) -> Option<LocalConstant> {
        let mut cache = self.unit_locals.borrow_mut();
        let unit = cache
            .entry(u)
            .or_insert_with(|| constant_locals(self.ast(u)));
        unit.get(&offset).copied()
    }

    // -- Potencialmente constante ---------------------------------------------

    /// `_reportNotPotentialConstants`: the first node that is not potentially
    /// constant, as `INVALID_CONSTANT`.
    fn not_potentially_constant(&self, cx: &Ctx, e: ExprId, in_const: bool) -> Option<R> {
        if self.any_form(cx) {
            return None;
        }
        let mut nodes = Vec::new();
        super::potential::the_collect(self, cx, e, in_const, &mut nodes);
        let n = nodes.first()?;
        Some(Constant::Invalid(Box::new(self.error(
            cx.unit,
            *n,
            c::INVALID_CONSTANT,
        ))))
    }

    /// The constant may have any form: the compiler looks only at its value
    /// ([`Ctx::of_pattern`]).
    fn any_form(&self, cx: &Ctx) -> bool {
        cx.of_pattern && self.table.for_compile
    }

    /// To the compiler a creation through `f` is the call of a function that it evaluates,
    /// with `const` or not: a constant constructor of an extension type, or a query of the
    /// environment (`visitStaticInvocation`, 3.14.5 `constant_evaluator.dart:5181`).
    fn is_called(&self, f: FunctionElementId) -> bool {
        let f = self.program.function(self.program.public(f));
        let of_extension_type =
            || (f.class).is_some_and(|k| self.program.class(k).kind == ClassKind::ExtensionType);
        let of_environment = || {
            Some(f.library) == self.core.core_library
                && [self.sym_from_environment, self.sym_has_environment].contains(&Some(f.name))
        };
        f.const_ && (of_extension_type() || of_environment())
    }

    // -- Constructors ----------------------------------------------------------

    /// The type of a creation: the node's static type, otherwise the raw class.
    fn creation_type(&mut self, u: UnitId, e: ExprId, f: FunctionElementId) -> TypeId {
        let t = self.the_static(u, e);
        if matches!(
            self.table.get(t),
            Type::Interface { .. } | Type::ExtensionType { .. }
        ) {
            return t;
        }
        let Some(k) = self.program.function(f).class else {
            return self.core.dynamic_;
        };
        let n = self.program.class(k).type_params.len();
        self.table.intern(Type::Interface {
            class: k,
            args: vec![self.core.dynamic_; n].into_boxed_slice(),
            nullable: false,
        })
    }

    /// The forwarded constructor of `class B = A with M` (without an element in
    /// the model): the one with the same name in the first superclass that is
    /// not a mixin application, with the creation's type (`B`). Evaluating the
    /// forwarder is evaluating the superclass constructor with the same
    /// arguments.
    pub(super) fn forwarded_constructor(
        &self,
        u: UnitId,
        e: ExprId,
        the_name: Option<SymbolId>,
    ) -> Option<(FunctionElementId, TypeId)> {
        let typ = self.the_static(u, e);
        let Type::Interface { class, .. } = self.table.get(typ) else {
            return None;
        };
        if self.program.class(*class).kind != ClassKind::MixinApplication {
            return None;
        }
        // `C.new` and `C()` are the unnamed constructor (the empty symbol).
        let empty = self.interner.lookup("");
        let the_key = match the_name {
            Some(n) if self.interner.resolve(n) != "new" => Some(n),
            _ => empty,
        };
        let (f, _) = self.program.constructor_or_forwarded(*class, the_key?)?;
        Some((f, typ))
    }

    /// [`Self::forwarded_constructor`] of a creation written without a keyword:
    /// the call `e` of `tgt`, which names a class (`E`, `p.E`, `E<int>`) or its
    /// constructor (`E.name`).
    pub(super) fn forwarded_call(
        &self,
        u: UnitId,
        e: ExprId,
        tgt: ExprId,
    ) -> Option<(FunctionElementId, TypeId)> {
        let ast = self.ast(u);
        let class = |mut e: ExprId| {
            if let ExprKind::TypeArguments { target, .. } = &ast.expr(e).kind {
                e = *target;
            }
            matches!(
                self.resolved(u, e),
                Some(Resolved::Element(Element::Class(_) | Element::Typedef(_)))
            )
        };
        let the_name = match &ast.expr(tgt).kind {
            // `.name(…)`: the class is the context's.
            ExprKind::DotShorthand { name, .. } if class(tgt) => Some(name.sym),
            _ if class(tgt) => None,
            ExprKind::Property { target, name, .. } if class(*target) => Some(name.sym),
            _ => return None,
        };
        self.forwarded_constructor(u, e, the_name)
    }

    /// [`field_forbids_const`] of the mixin `m`.
    pub(super) fn field_forbids_const(&self, m: ClassId) -> bool {
        field_forbids_const(self.program, self.table, m)
    }

    /// [`forwards_const`] of the class of `typ`.
    pub(super) fn forwards_const(&self, typ: TypeId) -> bool {
        let Type::Interface { class, .. } = self.table.get(typ) else {
            return false;
        };
        forwards_const(self.program, self.table, *class)
    }

    /// `_InstanceCreationEvaluator.evaluate` for a written creation (`e` is the
    /// error node; `the_keyword`, the written `new`/`const`).
    fn call_constructor(
        &mut self,
        cx: &Ctx,
        e: ExprId,
        (f, typ): (FunctionElementId, Option<TypeId>),
        args: &ast::Arguments,
        the_keyword: Option<Span>,
        in_const_args: bool,
    ) -> R {
        let u = cx.unit;
        let forwarded = typ.is_some();
        let typ = match typ {
            Some(t) => t,
            None => self.creation_type(u, e, f),
        };
        let error = ErrorAt {
            unit: u,
            span: self.span(u, e),
        };
        self.mark_creation_arguments(u, e, args);
        let r = self.evaluate_call(
            cx,
            error,
            (f, typ),
            &CallArguments::Ast(args),
            the_keyword,
            in_const_args,
        );
        // To the analyzer the forwarded constructor calls `super(x, …)` with its
        // parameters, and one without a value is not a constant.
        if forwarded && !self.table.for_compile && matches!(r, Constant::Value(_)) {
            let given = args.args.iter().filter(|a| a.name.is_none()).count();
            let parameters =
                (self.outline.functions.get(f.0 as usize)).map_or(&[][..], |d| &d.parameters[..]);
            let named = |p: Option<SymbolId>| args.args.iter().any(|a| a.name.map(|n| n.sym) == p);
            let missing = parameters.iter().enumerate().any(|(i, p)| match p.kind {
                ast::ParameterKind::Required => i >= given,
                ast::ParameterKind::Optional => false,
                ast::ParameterKind::Named => p.required && !named(p.external_name.or(p.name)),
            });
            if missing {
                return self.inv(u, e, c::INVALID_CONSTANT);
            }
        }
        r
    }

    /// Evaluates the call of constructor `f` with the arguments (`cx`'s
    /// `ConstantVisitor` for them), reporting at `error`.
    fn evaluate_call(
        &mut self,
        cx: &Ctx,
        error: ErrorAt,
        (f, typ): (FunctionElementId, TypeId),
        args: &CallArguments<'_>,
        the_keyword: Option<Span>,
        in_const_args: bool,
    ) -> R {
        // T3: the `const` is that of the public declaration (in the SDK, the
        // patch of `bool.fromEnvironment` and its siblings is a factory without
        // `const`).
        let fe = self.program.function(self.program.public(f));
        if !fe.const_ {
            let span = the_keyword.unwrap_or(error.span);
            return Constant::Invalid(Box::new(self.error(
                error.unit,
                span,
                c::CONST_WITH_NON_CONST,
            )));
        }
        let through = self.taken_through();
        if self.replay.is_none() && self.constructors_in_progress.contains(&f) {
            return Constant::Value(self.unknown(typ));
        }
        // Arguments (`_valueOf`: an unresolved one is reported and becomes a
        // fictitious object of the parameter's type).
        let params = self
            .outline
            .functions
            .get(f.0 as usize)
            .map(|d| d.parameters.clone())
            .unwrap_or_default();
        let mut positional_args: Vec<Value> = Vec::new();
        let mut named_args: Vec<NamedConstantArgument> = Vec::new();
        let mut positional_targets: Vec<Option<ArgumentTarget>> = Vec::new();
        match args {
            CallArguments::Ast(a) => {
                let mut i_pos = 0usize;
                let u = cx.unit;
                for arg in a.args.iter() {
                    let type_param = match arg.name {
                        Some(n) => params
                            .iter()
                            .find(|p| p.external_name.or(p.name) == Some(n.sym))
                            .map(|p| p.ty),
                        None => params.get(i_pos).map(|p| p.ty),
                    }
                    .unwrap_or(self.core.dynamic_);
                    let v = self.value_of(cx, arg.value, type_param, in_const_args);
                    let v = match v {
                        Constant::Value(v) => v,
                        i => return i,
                    };
                    let tgt = Some((u, self.span(u, arg.value), self.the_static(u, arg.value)));
                    match arg.name {
                        Some(n) => {
                            let s = Span {
                                start: n.span.start,
                                end: self.span(u, arg.value).end,
                            };
                            named_args.push((
                                n.sym,
                                v,
                                Some((u, s, self.the_static(u, arg.value))),
                            ));
                        }
                        None => {
                            positional_args.push(v);
                            positional_targets.push(tgt);
                            i_pos += 1;
                        }
                    }
                }
            }
            CallArguments::Values {
                positional: p,
                named: n,
            } => {
                positional_args = p.clone();
                positional_targets = vec![None; p.len()];
                named_args = n.iter().map(|(s, v)| (*s, v.clone(), None)).collect();
            }
        }
        let written = f;
        // `const` factory redirections up to a constructor that is not one.
        let (f, typ) = match self.follow_redirections(f, typ) {
            (Function::Element(f), typ) => (f, typ),
            (Function::Primary(k), typ) => {
                let Some(v) = positional_args.into_iter().next() else {
                    return Constant::Value(self.unknown(typ));
                };
                let (unit, span, static_) = (positional_targets.first().copied().flatten())
                    .map_or((error.unit, error.span, None), |(u, s, t)| (u, s, Some(t)));
                let expected = self.representation_of(k, typ);
                return self.checked_representation(v, expected, ErrorAt { unit, span }, static_);
            }
            (_, typ) => return Constant::Value(self.unknown(typ)),
        };
        // What is under way is the constructor that a factory redirects to.
        if f != written && self.replay.is_none() && self.constructors_in_progress.contains(&f) {
            return Constant::Value(self.unknown(typ));
        }
        // The constructor is not cycle-free (`isCycleFree`,
        // `evaluation.dart:3090-3099`): an unknown of the type, without an error.
        if self.graph.constructors_in_cycle.contains(&f) {
            return Constant::Value(self.unknown(typ));
        }
        let fe = self.program.function(f);
        let Some(k) = fe.class else {
            return Constant::Value(self.unknown(typ));
        };
        if fe.factory
            || (!self.the_inferred.contains(&fe.library) && !self.structural_annotation(f))
            || fe.kind == FunctionKind::SyntheticConstructor
                && self.program.class(k).kind == ClassKind::MixinApplication
        {
            let object = self.call_factory(error, f, typ, &positional_args, &named_args);
            return match object {
                Constant::Value(v) if self.program.library(fe.library).uri == "dart:ffi" => {
                    let positional = params.iter().zip(positional_args);
                    let positional = positional.filter_map(|(p, v)| Some((p.name?, v)));
                    let named = named_args.into_iter().map(|(n, v, _)| (n, v));
                    let created = self.created_by(written);
                    let arguments = positional.chain(named);
                    let arguments = arguments.map(|(n, v)| (Field::MemberName(n), v));
                    let fields = std::iter::once((Field::Constructor, created));
                    let state = InstanceState::Generic {
                        fields: Rc::new(fields.chain(arguments).collect()),
                        unknown: true,
                    };
                    Constant::Value(Value { state, ..v })
                }
                object => object,
            };
        }
        if !self.replay_constructor(f) {
            return Constant::Value(self.unknown(typ));
        }
        self.constructors_in_progress.push(f);
        let through = through.unwrap_or_else(|| self.application_of(typ, k));
        let defaults = self.replayed_defaults(f, k, through, positional_args.len(), |name| {
            named_args.iter().any(|(n, _, _)| *n == name)
        });
        let environment = self.enter_constructor(f, k);
        let r = self.call_generator(
            error,
            f,
            k,
            typ,
            positional_args,
            positional_targets,
            named_args,
            defaults,
        );
        self.leave_constructor(environment);
        self.constructors_in_progress.pop();
        r
    }

    /// The constructor `f`, as the value of [`Field::Constructor`].
    fn created_by(&self, f: FunctionElementId) -> Value {
        Value::new(
            self.core.function,
            InstanceState::Function {
                element: Function::Element(f),
                args: None,
                alias: None,
            },
        )
    }

    /// `_valueOf`.
    fn value_of(&mut self, cx: &Ctx, e: ExprId, default_type: TypeId, in_const: bool) -> R {
        match self.evaluate(cx, e, in_const) {
            Constant::Invalid(i) if i.unresolved => {
                if cx.report && !i.avoid_report {
                    self.reports.push((*i).clone());
                }
                let t = self.erase(default_type);
                Constant::Value(Value::new(t, InstanceState::Null { invalid: true }))
            }
            r => r,
        }
    }

    /// `_followConstantRedirectionChain`.
    fn follow_redirections(
        &mut self,
        mut f: FunctionElementId,
        mut typ: TypeId,
    ) -> (Function, TypeId) {
        let mut seen = vec![f];
        loop {
            let fe = self.program.function(f);
            if !fe.factory {
                break;
            }
            if fe
                .class
                .is_some_and(|k| self.interner.resolve(self.program.class(k).name) == "Symbol")
                && Some(fe.library) == self.core.core_library
            {
                break;
            }
            let Some((g, t)) = self.redirection_target(f, typ) else {
                break;
            };
            let g = match g {
                Function::Element(g) => g,
                primary => return (primary, t),
            };
            if !self.program.function(self.program.public(g)).const_ || seen.contains(&g) {
                break;
            }
            seen.push(g);
            f = g;
            typ = t;
        }
        (Function::Element(f), typ)
    }

    /// The constructor of the class `k` with the key `key`, as the target of a constant
    /// factory: one of its elements, or the primary of an extension type, when `const`.
    fn constant_target(&self, k: ClassId, key: SymbolId) -> Option<Function> {
        if let Some((g, _)) = self.program.constructor_or_forwarded(k, key) {
            return Some(Function::Element(g));
        }
        let d = self.program.class(k).decl?;
        let ast::DeclKind::ExtensionType(et) = &self.ast(d.unit).decl(d.decl).kind else {
            return None;
        };
        let written = match self.interner.resolve(key) {
            "new" => self.interner.lookup(""),
            _ => Some(key),
        };
        (et.const_ && et.constructor_key(self.interner) == written).then_some(Function::Primary(k))
    }

    /// The constructor that factory `f` redirects to (`= C.the_name`), and the
    /// instantiated type.
    fn redirection_target(
        &mut self,
        f: FunctionElementId,
        typ: TypeId,
    ) -> Option<(Function, TypeId)> {
        let FunctionRef::Constructor { unit, member } = self.program.function(f).node else {
            return None;
        };
        let ast::MemberKind::Constructor(k) = &self.ast(unit).member(member).kind else {
            return None;
        };
        let r = k.redirect.as_ref()?;
        // The type that the inference gave the target, in the type parameters of
        // the factory's class. The analyzer reads the written type, except that
        // of an alias (`= Alias.name`), which only the inference expands.
        if let Some(&target) = self
            .body
            .units
            .get(unit.0 as usize)
            .and_then(|b| b.redirect_types.get(&r.ty))
            .filter(|_| {
                self.table.for_compile
                    || crate::redirection::class_and_constructor(self.program, unit, r).is_none()
            })
        {
            let (tgt, name) = crate::redirection::aliased_class_and_constructor(
                self.program,
                self.outline,
                self.table,
                unit,
                r,
            )?;
            let key = match name.filter(|n| self.interner.resolve(n.sym) != "new") {
                Some(n) => n.sym,
                None => self.interner.lookup("")?,
            };
            let g = self.constant_target(tgt, key)?;
            let owner = self.program.function(f).class?;
            let params = &self.outline.classes[owner.0 as usize].type_params;
            let map = match self.table.get(typ) {
                Type::Interface { class, args, .. }
                | Type::ExtensionType {
                    decl: class, args, ..
                } if *class == owner => params.iter().copied().zip(args.iter().copied()).collect(),
                _ => HashMap::new(),
            };
            return Some((g, crate::ops::substitute(target, &map, self.table)));
        }
        let ast::TypeKind::Named { name, .. } = &self.ast(unit).ty(r.ty).kind else {
            return None;
        };
        // `C.the_name` without an import prefix is class `C` and constructor `the_name`
        // (the parser does not tell it apart from a prefixed type).
        let mut the_constructor = r.constructor.map(|n| n.sym);
        let b = match &name[..] {
            [n] => self.program.lookup_in_unit(unit, n.sym),
            [p, n] => match self.program.lookup_prefixed_in_unit(unit, p.sym, n.sym) {
                Some(b) => Some(b),
                None if the_constructor.is_none() => {
                    the_constructor = Some(n.sym);
                    self.program.lookup_in_unit(unit, p.sym)
                }
                None => None,
            },
            _ => None,
        }?;
        let Some(Element::Class(tgt)) = b.getter else {
            return None;
        };
        let the_key = match the_constructor {
            Some(n) => n,
            None => self.interner.lookup("")?,
        };
        let g = self.constant_target(tgt, the_key)?;
        // The type arguments go through the declaration
        // (`ConstructorMember.redirectedConstructor`): a written target whose
        // arguments are type parameters of the factory's class
        // (`= _EmptyStream<T>`) takes those of `typ`; without arguments, those
        // of the original type when the class is the same; otherwise, raw.
        let raw = |m: &mut Self| {
            let n = m.program.class(tgt).type_params.len();
            m.created_type(tgt, vec![m.core.dynamic_; n])
        };
        let written_args: Vec<ast::TypeId> = match &self.ast(unit).ty(r.ty).kind {
            ast::TypeKind::Named { args, .. } => args.to_vec(),
            _ => Vec::new(),
        };
        let t = match self.table.get(typ).clone() {
            Type::Interface { class, args, .. }
            | Type::ExtensionType {
                decl: class, args, ..
            } if !written_args.is_empty() => {
                let params = &self.program.class(class).type_params;
                let mapped: Option<Vec<TypeId>> = written_args
                    .iter()
                    .map(|&w| {
                        let wt = self.ast(unit).ty(w);
                        match &wt.kind {
                            ast::TypeKind::Named { name, args: inner }
                                if name.len() == 1 && inner.is_empty() && !wt.nullable =>
                            {
                                params
                                    .iter()
                                    .position(|p| p.name == name[0].sym)
                                    .and_then(|i| args.get(i).copied())
                            }
                            _ => None,
                        }
                    })
                    .collect();
                match mapped {
                    Some(a) if a.len() == self.program.class(tgt).type_params.len() => {
                        self.created_type(tgt, a)
                    }
                    _ => raw(self),
                }
            }
            Type::Interface { class, .. } | Type::ExtensionType { decl: class, .. }
                if class == tgt =>
            {
                typ
            }
            _ => raw(self),
        };
        Some((g, t))
    }

    /// The type of an object that a constructor of `k` creates.
    fn created_type(&mut self, k: ClassId, args: Vec<TypeId>) -> TypeId {
        let (args, nullable) = (args.into_boxed_slice(), false);
        self.table
            .intern(if self.program.class(k).kind == ClassKind::ExtensionType {
                Type::ExtensionType {
                    decl: k,
                    args,
                    nullable,
                }
            } else {
                Type::Interface {
                    class: k,
                    args,
                    nullable,
                }
            })
    }

    /// The field formals of core's `pragma` and of the interop annotations
    /// (`JS`, `JSExport`) need no SDK body inference. A changed body,
    /// initializer, default or inheritance keeps the constructor opaque.
    fn structural_annotation(&self, f: FunctionElementId) -> bool {
        let function = self.program.function(f);
        let Some(class) = function.class else {
            return false;
        };
        let declaration = self.program.class(class);
        let formals: &[(&str, ast::ParameterKind)] = match (
            &*self.program.library(function.library).uri,
            self.interner.resolve(declaration.name),
        ) {
            ("dart:core", "pragma") => &[
                ("name", ast::ParameterKind::Required),
                ("options", ast::ParameterKind::Optional),
            ],
            ("dart:js_interop" | "dart:_js_annotations", "JS" | "JSExport") => {
                &[("name", ast::ParameterKind::Optional)]
            }
            _ => return false,
        };
        if !function.const_
            || function.external
            || function.factory
            || declaration.supertype_class != self.core.object_class
            || !declaration.type_params.is_empty()
            || !self.outline.classes[class.0 as usize].mixins.is_empty()
            || declaration.fields.len() != formals.len()
        {
            return false;
        }
        let FunctionRef::Constructor { unit, member } = function.node else {
            return false;
        };
        let ast::MemberKind::Constructor(constructor) = &self.ast(unit).member(member).kind else {
            return false;
        };
        if !matches!(constructor.body, ast::FunctionBody::Empty)
            || !constructor.initializers.is_empty()
            || constructor.redirect.is_some()
            || constructor.parameters.len() != formals.len()
        {
            return false;
        }
        // A default that is a plain string is the same in every library.
        let opaque = |value: ast::ExprId| match &self.ast(unit).expr(value).kind {
            ast::ExprKind::String(s) => s.constant_value().is_none(),
            _ => true,
        };
        for (parameter, &(name, kind)) in constructor.parameters.iter().zip(formals) {
            if !parameter.this_
                || parameter.super_
                || parameter.kind != kind
                || parameter.default_value.is_some_and(opaque)
                || parameter
                    .name
                    .is_none_or(|n| self.interner.resolve(n.sym) != name)
            {
                return false;
            }
        }
        declaration.fields.iter().all(|&field| {
            let variable = self.program.variable(field);
            if !variable.final_
                || variable.static_
                || variable.late
                || (formals.iter()).all(|f| f.0 != self.interner.resolve(variable.name))
            {
                return false;
            }
            let VariableRef::Field {
                unit,
                member,
                index,
            } = variable.node
            else {
                return false;
            };
            match &self.ast(unit).member(member).kind {
                ast::MemberKind::Field(fields) => fields
                    .variables
                    .get(index)
                    .is_some_and(|f| f.initializer.is_none()),
                _ => false,
            }
        })
    }

    /// Whether `v` is a `String`; for a compiler, also what may be one.
    fn is_a_string(&mut self, v: &Value) -> bool {
        v.ty == self.core.string || self.table.for_compile && self.matches_type(v, self.core.string)
    }

    /// `evaluateFactoryConstructorCall`.
    fn call_factory(
        &mut self,
        error: ErrorAt,
        f: FunctionElementId,
        typ: TypeId,
        positional_args: &[Value],
        named_args: &[NamedConstantArgument],
    ) -> R {
        let fe = self.program.function(f);
        let the_name = fe.name;
        let cls = fe.class;
        let of_core = Some(fe.library) == self.core.core_library;
        let first = positional_args.first();
        let n_args = positional_args.len() + named_args.len();
        let exception = |m: &Engine<'_>| {
            Constant::Invalid(Box::new(m.error(
                error.unit,
                error.span,
                c::CONST_EVAL_THROWS_EXCEPTION,
            )))
        };
        if of_core && Some(the_name) == self.sym_from_environment {
            // `_checkFromEnvironmentArguments`.
            let ok = (1..=2).contains(&n_args)
                && positional_args.len() == 1
                && first.is_some_and(|p| self.is_a_string(p))
                && (named_args.is_empty()
                    || named_args.len() == 1
                        && Some(named_args[0].0) == self.sym_default_value
                        && (named_args[0].1.ty == self.core.null
                            || self.matches_type(&named_args[0].1, typ)));
            if !ok {
                return exception(self);
            }
            // A compilation has the declarations that the conditional imports see, and the
            // analyzer has none, so that every name has its default value.
            let environment = self.environment;
            let name = first.and_then(Value::as_text);
            if self.table.for_compile && (environment.is_none() || name.is_none()) {
                return Constant::Value(self.unknown(typ));
            }
            let name = name.and_then(|name| String::from_utf16(name).ok());
            let declared = environment.zip(name.as_deref());
            if cls == self.core.string_class {
                if let Some(value) = declared.and_then(|(all, name)| all.get(name)) {
                    return Constant::Value(Value::new(
                        typ,
                        InstanceState::Str(Some(the_text(value))),
                    ));
                }
            } else if cls == self.core.bool_class {
                // The one name that the analyzer leaves open.
                if environment.is_none() && name.as_deref() == Some("dart.library.js_util") {
                    return Constant::Value(self.unknown(typ));
                }
                if let Some(value) = declared.and_then(|(all, name)| all.boolean(name)) {
                    return Constant::Value(Value::new(typ, InstanceState::Bool(Some(value))));
                }
            } else if cls == self.core.int_class {
                if let Some(value) = declared.and_then(|(all, name)| all.integer(name)) {
                    return Constant::Value(self.number(match value {
                        EnvironmentInteger::Native(i) => InstanceState::Int(Some(i)),
                        EnvironmentInteger::JavaScript(d) => super::value::js_int(d),
                    }));
                }
            } else {
                return Constant::Value(self.unknown(typ));
            }
            if let Some((_, value, _)) = named_args.first() {
                return Constant::Value(value.clone());
            }
            let state = if cls == self.core.string_class {
                InstanceState::Str(Some(the_text("")))
            } else if cls == self.core.bool_class {
                InstanceState::Bool(Some(false))
            } else {
                InstanceState::Int(Some(0))
            };
            return Constant::Value(Value::new(typ, state));
        }
        if of_core
            && Some(the_name) == self.sym_has_environment
            && cls.is_some()
            && cls == self.core.bool_class
        {
            let Some(environment) = self.environment else {
                let known = (!self.table.for_compile).then_some(false);
                return Constant::Value(Value::bool_(self.core, known));
            };
            let known = first.and_then(Value::as_text).map(|text| {
                String::from_utf16(text)
                    .ok()
                    .is_some_and(|name| environment.get(&name).is_some())
            });
            return Constant::Value(Value::bool_(self.core, known));
        }
        if of_core
            && self.interner.resolve(the_name).is_empty()
            && cls.is_some_and(|k| self.interner.resolve(self.program.class(k).name) == "Symbol")
            && n_args == 1
        {
            let name = first.filter(|p| positional_args.len() == 1 && self.is_a_string(p));
            let Some(name) = name else {
                return exception(self);
            };
            let Some(s) = name.as_text() else {
                // The name of a symbol that is not known: an error only for the analyzer.
                if self.table.for_compile {
                    return Constant::Value(self.unknown(typ));
                }
                return exception(self);
            };
            let s = String::from_utf16_lossy(s);
            let symbol = SymbolValue {
                name: s.into(),
                library: None,
            };
            return Constant::Value(Value::new(typ, InstanceState::Symbol(Some(symbol))));
        }
        let mut value = self.unknown(typ);
        value.of_sdk = self.program.library(fe.library).is_sdk;
        // The analyzer does not know what a factory gives either.
        value.unread = !fe.factory;
        Constant::Value(value)
    }

    /// `_checkFields`: what the `final` fields of `k` with an initializer in the declaration
    /// give to each object whose type arguments are `types`.
    fn declared_fields(
        &mut self,
        k: ClassId,
        types: &HashMap<TypeParamId, TypeId>,
    ) -> Result<DeclaredFields, Box<Invalid>> {
        let mut found = DeclaredFields::default();
        for v in self.program.class(k).fields.clone() {
            let var = self.program.variable(v);
            if !(var.final_ || var.const_) || var.static_ || var.late {
                continue;
            }
            let Some((u, e)) = super::cycles::the_initializer(self, v) else {
                continue;
            };
            let x = match self.variable_value(v) {
                Some(Constant::Value(x)) => x,
                // For a compiler it is an error of who creates the object, unless it reads
                // the parameters of a primary constructor or the type arguments.
                Some(Constant::Invalid(_)) if self.table.for_compile && self.inferred_(u) => {
                    found.with_parameters.push((v, u, e));
                    continue;
                }
                _ => continue,
            };
            let field = &self.outline.variables[v.0 as usize];
            let declared = (field.declared_type.or(field.inferred)).unwrap_or(self.core.dynamic_);
            let field_type = crate::ops::substitute(declared, types, self.table);
            if !self.matches_type(&x, field_type) {
                let code = c::CONST_CONSTRUCTOR_FIELD_TYPE_MISMATCH;
                let mut i = self.error(u, self.span(u, e), code);
                i.args = vec![
                    self.format(x.ty),
                    self.interner.resolve(var.name).to_string(),
                    self.format(field_type),
                ];
                // `hasTypeParameterReference(field.type)`: the field's declared type,
                // before the substitution (`final T x` with `C<String>`), makes the
                // mismatch an evaluation exception, reported as
                // `CONST_EVAL_THROWS_EXCEPTION` at the creation, with the field's
                // context message.
                i.exception = self.mentions_parameter(declared);
                return Err(Box::new(i));
            }
            let x = self.expected(x, field_type);
            found.values.push((Field::MemberName(var.name), x));
        }
        Ok(found)
    }

    /// The fields of `rest` in the object that `error` creates, evaluated with the
    /// parameters `lexical` and the type arguments `types` of its constructor.
    fn fields_with_parameters(
        &mut self,
        error: ErrorAt,
        lib: LibraryId,
        rest: Vec<(VariableId, UnitId, ExprId)>,
        lexical: &HashMap<SymbolId, Value>,
        types: &HashMap<TypeParamId, TypeId>,
    ) -> Result<Vec<(Field, Value)>, Box<Invalid>> {
        let mut fields = Vec::with_capacity(rest.len());
        for (v, unit, e) in rest {
            let cx = Ctx {
                unit,
                lib,
                lexical: Some(Rc::new(lexical.clone())),
                types: Some(Rc::new(types.clone())),
                report: false,
                of_pattern: self.of_any_form(v),
            };
            let field = &self.outline.variables[v.0 as usize];
            let field_type = (field.declared_type.or(field.inferred)).unwrap_or(self.core.dynamic_);
            let field_type = crate::ops::substitute(field_type, types, self.table);
            match self.evaluate(&cx, e, false) {
                Constant::Value(x) if self.matches_type(&x, field_type) => {
                    let x = self.expected(x, field_type);
                    let name = self.program.variable(v).name;
                    fields.push((Field::MemberName(name), x));
                }
                _ => {
                    let code = c::CONST_EVAL_THROWS_EXCEPTION;
                    return Err(Box::new(self.error(error.unit, error.span, code)));
                }
            }
        }
        Ok(fields)
    }

    /// The object of a constant of the enum `k`, of type `typ`, by the constructor that an
    /// enum without a generative one has.
    fn implicit_enum_object(&mut self, error: ErrorAt, k: ClassId, typ: TypeId) -> R {
        let parameters = self.outline.classes.get(k.0 as usize);
        let types: HashMap<TypeParamId, TypeId> = match (parameters, self.table.get(typ)) {
            (Some(d), Type::Interface { args, .. }) if d.type_params.len() == args.len() => {
                (d.type_params.iter().copied())
                    .zip(args.iter().copied())
                    .collect()
            }
            _ => HashMap::new(),
        };
        let lib = self.program.class(k).library;
        let fields = self.declared_fields(k, &types).and_then(|declared| {
            let rest = declared.with_parameters;
            let rest = self.fields_with_parameters(error, lib, rest, &HashMap::new(), &types)?;
            Ok([declared.values, rest].concat())
        });
        match fields {
            Ok(fields) => Constant::Value(Value::new(
                typ,
                InstanceState::Generic {
                    fields: Rc::new(fields),
                    unknown: false,
                },
            )),
            Err(i) => Constant::Invalid(i),
        }
    }

    /// `evaluateGenerativeConstructorCall`.
    #[allow(clippy::too_many_arguments)]
    fn call_generator(
        &mut self,
        error: ErrorAt,
        f: FunctionElementId,
        k: ClassId,
        typ: TypeId,
        positional_args: Vec<Value>,
        positional_targets: Vec<Option<ArgumentTarget>>,
        named_args: Vec<NamedConstantArgument>,
        mut defaults: HashMap<usize, Option<Value>>,
    ) -> R {
        let lib = self.program.function(f).library;
        // Substitution of the class's type parameters.
        let class_params = self
            .outline
            .classes
            .get(k.0 as usize)
            .map(|d| d.type_params.clone())
            .unwrap_or_default();
        // The object is a `typ`, whose superclass `k` declares the constructor
        // when a mixin application forwards it (`class E = C<int> with M;`).
        let declaring = (self.outline.hierarchy)
            .supertype_of(typ, k, self.table, self.core)
            .unwrap_or(typ);
        let type_args: Vec<TypeId> = match self.table.get(declaring) {
            Type::Interface { args, .. } | Type::ExtensionType { args, .. } => args.to_vec(),
            _ => Vec::new(),
        };
        let mut types_map: HashMap<TypeParamId, TypeId> = HashMap::new();
        if class_params.len() == type_args.len() {
            for (p, a) in class_params.iter().zip(type_args.iter()) {
                types_map.insert(*p, *a);
            }
        }
        let subst = |m: &mut Engine<'_>, t: TypeId| -> TypeId {
            if types_map.is_empty() {
                t
            } else {
                crate::ops::substitute(t, &types_map, m.table)
            }
        };
        let DeclaredFields {
            values: mut the_fields,
            mut with_parameters,
        } = match self.declared_fields(k, &types_map) {
            Ok(declared) => declared,
            Err(i) => return Constant::Invalid(i),
        };
        // `_checkParameters`.
        let FunctionRef::Constructor { unit: cu, member } = self.program.function(f).node else {
            if !with_parameters.is_empty() {
                let code = c::CONST_EVAL_THROWS_EXCEPTION;
                return Constant::Invalid(Box::new(self.error(error.unit, error.span, code)));
            }
            // Synthetic constructor: no parameters or initializers.
            let g = self.complete_generator(
                error,
                f,
                k,
                typ,
                lib,
                the_fields,
                None,
                Vec::new(),
                HashMap::new(),
                types_map,
            );
            return self.finish_generator(g);
        };
        let ast::MemberKind::Constructor(ctor) = &self.ast(cu).member(member).kind else {
            return Constant::Value(self.unknown(typ));
        };
        let type_params_list = self
            .outline
            .functions
            .get(f.0 as usize)
            .map(|d| d.parameters.clone())
            .unwrap_or_default();
        let mut lexical: HashMap<SymbolId, Value> = HashMap::new();
        let mut i_pos = 0usize;
        for (i, p) in ctor.parameters.iter().enumerate() {
            let Some(the_name) = p.name else { continue };
            let external = p.external_name().map(|n| n.sym).unwrap_or(the_name.sym);
            let type_p = type_params_list
                .get(i)
                .map(|d| d.ty)
                .unwrap_or(self.core.dynamic_);
            let type_p = subst(self, type_p);
            let (mut the_value, tgt) = if p.kind == ast::ParameterKind::Named {
                match named_args.iter().find(|(n, _, _)| *n == external) {
                    Some((_, v, a)) => (Some(v.clone()), *a),
                    None => (None, None),
                }
            } else {
                let r = (
                    positional_args.get(i_pos).cloned(),
                    positional_targets.get(i_pos).copied().flatten(),
                );
                i_pos += 1;
                r
            };
            // Only an optional one (`isOptional`) receives the default; a missing
            // `required` named one is left without a value.
            if the_value.is_none() && p.kind != ast::ParameterKind::Required && !p.required {
                the_value = match defaults.remove(&i) {
                    Some(value) => value,
                    None => {
                        // The parameters are not the constructor: one of its defaults may
                        // create with it, with that argument given.
                        let constructor = self.constructors_in_progress.pop();
                        let value = self.parameter_default(f, cu, lib, i, p);
                        self.constructors_in_progress.extend(constructor);
                        value
                    }
                };
            }
            let Some(the_value) = the_value else { continue };
            let (au, aspan, astatic) = match tgt {
                Some((u, s, t)) => (u, s, Some(t)),
                None => (error.unit, error.span, None),
            };
            let invalid = matches!(the_value.state, InstanceState::Null { invalid: true });
            if !invalid && !self.matches_type(&the_value, type_p) {
                let exception = astatic.is_some_and(|t| self.assignable(t, type_p));
                let mut e = self.error(au, aspan, c::CONST_CONSTRUCTOR_PARAM_TYPE_MISMATCH);
                e.args = vec![
                    self.format_without_alias(the_value.ty),
                    self.format_without_alias(type_p),
                ];
                e.exception = exception;
                return Constant::Invalid(Box::new(e));
            }
            let the_value = self.expected(the_value, type_p);
            if p.this_ {
                let field = self.program.class(k).fields.iter().copied().find(|v| {
                    self.program.variable(*v).name == the_name.sym
                        && !self.program.variable(*v).static_
                });
                if let Some(field) = field {
                    let field_type = self.outline.variables[field.0 as usize]
                        .declared_type
                        .or(self.outline.variables[field.0 as usize].inferred)
                        .unwrap_or(self.core.dynamic_);
                    let field_type = subst(self, field_type);
                    if field_type != type_p
                        && !invalid
                        && !self.matches_type(&the_value, field_type)
                    {
                        let mut e = self.error(au, aspan, c::CONST_CONSTRUCTOR_PARAM_TYPE_MISMATCH);
                        e.args = vec![
                            self.format_without_alias(the_value.ty),
                            self.format_without_alias(field_type),
                        ];
                        return Constant::Invalid(Box::new(e));
                    }
                    if the_fields
                        .iter()
                        .any(|(c, _)| *c == Field::MemberName(the_name.sym))
                    {
                        return Constant::Invalid(Box::new(self.error(
                            error.unit,
                            error.span,
                            c::CONST_EVAL_THROWS_EXCEPTION,
                        )));
                    }
                    let of_field = self.expected(the_value.clone(), field_type);
                    the_fields.push((Field::MemberName(the_name.sym), of_field));
                }
            }
            lexical.insert(the_name.sym, the_value);
        }
        // The object of a redirecting constructor is made by the other one.
        let redirects = (ctor.initializers.iter())
            .any(|init| matches!(init, ast::Initializer::Redirect { .. }));
        if redirects {
            with_parameters.clear();
        }
        match self.fields_with_parameters(error, lib, with_parameters, &lexical, &types_map) {
            Ok(rest) => the_fields.extend(rest),
            Err(i) => return Constant::Invalid(i),
        }
        // `super.x` parameters: implicit arguments of the super call.
        let mut implicit_supers: (Vec<Value>, Vec<(SymbolId, Value)>) = (Vec::new(), Vec::new());
        for p in ctor.parameters.iter() {
            if !p.super_ {
                continue;
            }
            let Some(n) = p.name else { continue };
            let Some(v) = lexical.get(&n.sym).cloned() else {
                continue;
            };
            if p.kind == ast::ParameterKind::Named {
                implicit_supers.1.push((n.sym, v));
            } else {
                implicit_supers.0.push(v);
            }
        }
        let inits: Vec<&ast::Initializer> = ctor.initializers.iter().collect();
        let g = self
            .complete_generator(
                error,
                f,
                k,
                typ,
                lib,
                the_fields,
                Some((cu, inits)),
                implicit_supers.0,
                lexical,
                types_map,
            )
            .con_super_named(implicit_supers.1);
        self.finish_generator(g)
    }

    /// The value of the parameter `i`, `p`, of the constructor `f` of unit `u`, without an
    /// argument; `None` when its default is no constant.
    pub(super) fn parameter_default(
        &mut self,
        f: FunctionElementId,
        u: UnitId,
        lib: LibraryId,
        i: usize,
        p: &ast::Parameter,
    ) -> Option<Value> {
        match p.default_value {
            // `super.x` without a default: that of the super constructor's parameter.
            None if p.super_ => Some(
                self.inherited_default(f, i)
                    .unwrap_or_else(|| Value::null(self.core)),
            ),
            None => Some(Value::null(self.core)),
            Some(d) => match self.default_value(u, lib, d) {
                Constant::Value(v) => Some(v),
                Constant::Invalid(_) => None,
            },
        }
    }

    /// The value of the parameter `i` of the constructor `f`, a `super.x` without
    /// a default of its own ([`crate::super_parameters`]); `None` is `null`. The
    /// analyzer takes the default of the superclass without looking at its type
    /// (`SuperFormalParameterElementImpl.evaluationResult`, 3.6.2
    /// `element.dart:1750-1761`), and then reports a mismatch; the CFE does not
    /// take one that does not fit.
    fn inherited_default(&mut self, f: FunctionElementId, i: usize) -> Option<Value> {
        let (unit, e) = self.inherited_default_expression(f, i)?;
        let library = self.program.unit(unit).library;
        match self.default_value(unit, library, e) {
            Constant::Value(v) => Some(v),
            Constant::Invalid(_) => None,
        }
    }

    /// The unit and the expression of [`Self::inherited_default`].
    pub(super) fn inherited_default_expression(
        &mut self,
        f: FunctionElementId,
        i: usize,
    ) -> Option<(UnitId, ExprId)> {
        let (owner, index) = if self.table.for_compile {
            crate::super_parameters::inherited_default(
                self.program,
                self.interner,
                self.table,
                Some(self.core),
                self.outline,
                Some(self.body),
                f,
                i,
            )?
        } else {
            crate::super_parameters::written_default(self.program, self.interner, f, i)?
        };
        let FunctionRef::Constructor { unit, member } = self.program.function(owner).node else {
            return None;
        };
        let ast::MemberKind::Constructor(k) = &self.ast(unit).member(member).kind else {
            return None;
        };
        Some((unit, k.parameters.get(index)?.default_value?))
    }

    /// `_checkInitializers`, `_checkSuperConstructorCall` and the object.
    #[allow(clippy::too_many_arguments)]
    fn complete_generator(
        &mut self,
        error: ErrorAt,
        f: FunctionElementId,
        k: ClassId,
        typ: TypeId,
        lib: LibraryId,
        mut the_fields: Vec<(Field, Value)>,
        inits: Option<(UnitId, Vec<&ast::Initializer>)>,
        super_positional_args: Vec<Value>,
        lexical: HashMap<SymbolId, Value>,
        types_map: HashMap<TypeParamId, TypeId>,
    ) -> Generator {
        let lexical = Rc::new(lexical);
        let types = Rc::new(types_map);
        let ctor_unit = inits.as_ref().map(|(u, _)| *u).unwrap_or(error.unit);
        let cxi = Ctx {
            unit: ctor_unit,
            lib,
            lexical: Some(lexical.clone()),
            types: Some(types.clone()),
            report: false,
            of_pattern: false,
        };
        let mut super_name: Option<SymbolId> = None;
        let mut super_args: Option<(UnitId, Vec<ast::Argument>)> = None;
        if let Some((cu, inits)) = inits {
            for init in inits {
                match init {
                    ast::Initializer::Field { name, value, .. } => {
                        let r = self.evaluate(&cxi, *value, false);
                        match r {
                            Constant::Value(mut v) => {
                                if the_fields
                                    .iter()
                                    .any(|(c, _)| *c == Field::MemberName(name.sym))
                                {
                                    return Generator::ready(Constant::Invalid(Box::new(
                                        self.error(
                                            error.unit,
                                            error.span,
                                            c::CONST_EVAL_THROWS_EXCEPTION,
                                        ),
                                    )));
                                }
                                let field =
                                    self.program.class(k).fields.iter().copied().find(|x| {
                                        self.program.variable(*x).name == name.sym
                                            && !self.program.variable(*x).static_
                                    });
                                if let Some(field) = field {
                                    let tc = self.outline.variables[field.0 as usize]
                                        .declared_type
                                        .or(self.outline.variables[field.0 as usize].inferred)
                                        .unwrap_or(self.core.dynamic_);
                                    let tc = if types.is_empty() {
                                        tc
                                    } else {
                                        crate::ops::substitute(tc, &types, self.table)
                                    };
                                    if !self.matches_type(&v, tc) {
                                        let static_ = self.the_static(cu, *value);
                                        let exception = self.assignable(static_, tc);
                                        let (eu, es) = if exception {
                                            (cu, self.span(cu, *value))
                                        } else {
                                            (error.unit, error.span)
                                        };
                                        let mut i = self.error(
                                            eu,
                                            es,
                                            c::CONST_CONSTRUCTOR_FIELD_TYPE_MISMATCH,
                                        );
                                        i.args = vec![
                                            self.format(v.ty),
                                            self.interner.resolve(name.sym).to_string(),
                                            self.format(tc),
                                        ];
                                        i.exception = exception;
                                        return Generator::ready(Constant::Invalid(Box::new(i)));
                                    }
                                    v = self.expected(v, tc);
                                }
                                the_fields.push((Field::MemberName(name.sym), v));
                            }
                            Constant::Invalid(i) if !i.exception => {
                                let n = self.error_in_initializer(
                                    &i,
                                    Some(f),
                                    "field initializer",
                                    error,
                                );
                                return Generator::ready(Constant::Invalid(Box::new(n)));
                            }
                            r => return Generator::ready(r),
                        }
                    }
                    ast::Initializer::Super {
                        constructor,
                        arguments,
                        ..
                    } => {
                        super_name = constructor.map(|n| n.sym);
                        super_args = Some((cu, arguments.args.to_vec()));
                    }
                    ast::Initializer::Redirect {
                        constructor,
                        arguments,
                        ..
                    } => {
                        let the_key = constructor
                            .map(|n| n.sym)
                            .or_else(|| self.interner.lookup(""));
                        let tgt = the_key
                            .and_then(|c| self.program.class(k).constructors.get(&c).copied());
                        if let Some(g) = tgt
                            && self.program.function(self.program.public(g)).const_
                        {
                            self.replay_through(None);
                            let r = self.evaluate_call(
                                &cxi,
                                error,
                                (g, typ),
                                &CallArguments::Ast(arguments),
                                None,
                                false,
                            );
                            return Generator::ready(r);
                        }
                        // `: this(x)` to the primary constructor of an extension type.
                        if tgt.is_none()
                            && (self.extension_primary_of(cu, k, constructor.map(|n| n.sym)))
                                .is_some_and(|et| et.const_)
                        {
                            let r = self.primary_value(&cxi, k, typ, arguments, false);
                            return Generator::ready(r);
                        }
                    }
                    ast::Initializer::Assert {
                        condition,
                        message,
                        span,
                    } => {
                        let r = self.evaluate(&cxi, *condition, false);
                        match r {
                            Constant::Value(v) => {
                                let v = self.expected(v, self.core.bool_);
                                if !v.state.is_bool() || v.as_bool() == Some(false) {
                                    let mut i = None;
                                    if let Some(m) = message
                                        && let Constant::Value(mv) = self.evaluate(&cxi, *m, false)
                                        && let Some(t) = mv.as_text()
                                    {
                                        let mut x = self.error(
                                            cu,
                                            *span,
                                            c::CONST_EVAL_ASSERTION_FAILURE_WITH_MESSAGE,
                                        );
                                        x.args = vec![String::from_utf16_lossy(t)];
                                        x.exception = true;
                                        i = Some(x);
                                    }
                                    let mut i = i.unwrap_or_else(|| {
                                        self.error(cu, *span, c::CONST_EVAL_ASSERTION_FAILURE)
                                    });
                                    i.exception = true;
                                    return Generator::ready(Constant::Invalid(Box::new(i)));
                                }
                            }
                            Constant::Invalid(i) if !i.exception => {
                                let n = self.error_in_initializer(
                                    &i,
                                    Some(f),
                                    "assert initializer",
                                    error,
                                );
                                return Generator::ready(Constant::Invalid(Box::new(n)));
                            }
                            r => return Generator::ready(r),
                        }
                    }
                }
            }
        }
        Generator {
            ready_engine: None,
            f: Some(f),
            error,
            k,
            ty: typ,
            fields: the_fields,
            super_name,
            super_args,
            super_positional_args,
            super_named_args: Vec::new(),
            cxi,
        }
    }

    /// `_checkSuperConstructorCall` and the final object.
    fn finish_generator(&mut self, g: Generator) -> R {
        if let Some(r) = g.ready_engine {
            return r;
        }
        let Generator {
            f,
            error,
            k,
            ty: typ,
            fields: mut the_fields,
            super_name,
            super_args,
            super_positional_args,
            super_named_args,
            cxi,
            ..
        } = g;
        let cls = self.program.class(k);
        if let Some(sup) = cls.supertype_class
            && Some(sup) != self.core.object_class
        {
            let the_key = super_name.or_else(|| self.interner.lookup(""));
            // Through a mixin application (`class E = A with M;`), the constructor
            // of `A` it forwards.
            let tgt = the_key.and_then(|c| self.program.constructor_or_forwarded(sup, c));
            if let Some((g, owner)) = tgt
                && self.program.function(self.program.public(g)).const_
            {
                let written = self.outline.classes.get(k.0 as usize);
                let mut super_type =
                    (written.and_then(|d| d.supertype)).unwrap_or(self.core.dynamic_);
                // The class that the `with` of `k` makes, or a named mixin application.
                let through = if !cls.mixin_classes.is_empty() {
                    Some(self.last_application(k))
                } else {
                    (owner != sup).then(|| self.last_application(sup))
                };
                if owner != sup {
                    let hierarchy = &self.outline.hierarchy;
                    super_type = hierarchy
                        .supertype_of(super_type, owner, self.table, self.core)
                        .unwrap_or(super_type);
                }
                let super_type = match cxi.types.as_ref() {
                    Some(m) if !m.is_empty() => crate::ops::substitute(super_type, m, self.table),
                    _ => super_type,
                };
                let r = match super_args {
                    Some((cu, args)) => {
                        let a = ast::Arguments {
                            span: error.span,
                            type_args: Box::new([]),
                            args: args.into_boxed_slice(),
                        };
                        let cx = Ctx {
                            unit: cu,
                            ..cxi.clone()
                        };
                        if super_positional_args.is_empty() && super_named_args.is_empty() {
                            self.replay_through(through);
                            self.evaluate_call(
                                &cx,
                                error,
                                (g, super_type),
                                &CallArguments::Ast(&a),
                                None,
                                false,
                            )
                        } else {
                            // Written arguments plus those of `super.x`.
                            let mut pos = super_positional_args.clone();
                            let mut the_named: Vec<(SymbolId, Value)> = super_named_args.clone();
                            for arg in a.args.iter() {
                                match self.evaluate(&cx, arg.value, false) {
                                    Constant::Value(v) => match arg.name {
                                        Some(n) => the_named.push((n.sym, v)),
                                        None => pos.push(v),
                                    },
                                    i => return i,
                                }
                            }
                            self.replay_through(through);
                            self.evaluate_call(
                                &cx,
                                error,
                                (g, super_type),
                                &CallArguments::Values {
                                    positional: pos,
                                    named: the_named,
                                },
                                None,
                                false,
                            )
                        }
                    }
                    None => {
                        self.replay_through(through);
                        self.evaluate_call(
                            &cxi,
                            error,
                            (g, super_type),
                            &CallArguments::Values {
                                positional: super_positional_args,
                                named: super_named_args,
                            },
                            None,
                            false,
                        )
                    }
                };
                match r {
                    Constant::Value(v) => the_fields.push((Field::Super, v)),
                    Constant::Invalid(i) if !i.exception => {
                        let mut n = if i.context.is_empty() {
                            self.error_in_initializer(&i, f, "super constructor invocation", error)
                        } else {
                            let mut n = (*i).clone();
                            n.unit = error.unit;
                            n.span = error.span;
                            n
                        };
                        if !i.context.is_empty()
                            && let Some(x) = f.and_then(|f| self.constructor_stack(g, f))
                        {
                            n.context.push(x);
                        }
                        return Constant::Invalid(Box::new(n));
                    }
                    Constant::Invalid(mut i) => {
                        if let Some(x) = f.and_then(|f| self.constructor_stack(g, f)) {
                            i.context.push(x);
                        }
                        return Constant::Invalid(i);
                    }
                }
            }
        }
        if cls.kind == ClassKind::ExtensionType
            && let Some(rep) = cls.representation
        {
            let the_name = self.program.variable(rep).name;
            if let Some((_, v)) = the_fields
                .iter()
                .find(|(c, _)| *c == Field::MemberName(the_name))
            {
                return Constant::Value(v.clone());
            }
        }
        let t = self.erase(typ);
        Constant::Value(Value::new(
            t,
            InstanceState::Generic {
                fields: Rc::new(the_fields),
                unknown: false,
            },
        ))
    }

    /// Default value of a parameter (cached by expression).
    fn default_value(&mut self, u: UnitId, lib: LibraryId, d: ExprId) -> Constant {
        let kept = self.replay.is_none();
        if kept {
            if let Some(r) = self.patterns.get(&(u, d)) {
                return r.clone();
            }
            // One that needs itself is not known.
            if !self.defaults_in_progress.insert((u, d)) {
                return Constant::Value(self.unknown(self.core.dynamic_));
            }
        }
        let cx = Ctx::simple(u, lib);
        let saved = std::mem::take(&mut self.creation_args);
        let r = self.evaluate(&cx, d, false);
        self.creation_args = saved;
        if kept {
            self.defaults_in_progress.remove(&(u, d));
            self.patterns.insert((u, d), r.clone());
        }
        r
    }

    /// The result of evaluating the default `d` (for the verifier).
    pub fn default_result(&mut self, u: UnitId, lib: LibraryId, d: ExprId) -> Constant {
        self.default_value(u, lib, d)
    }
}

/// Where a constructor error is reported (`_errorNode`).
#[derive(Clone, Copy, Debug)]
pub struct ErrorAt {
    pub unit: UnitId,
    pub span: Span,
}

/// The arguments of a constructor call: written ones, or already evaluated
/// (implicit super, `super.x`).
enum CallArguments<'x> {
    Ast(&'x ast::Arguments),
    Values {
        positional: Vec<Value>,
        named: Vec<(SymbolId, Value)>,
    },
}

/// The fields of an object that have an initializer in the declaration of its class.
#[derive(Default)]
struct DeclaredFields {
    values: Vec<(Field, Value)>,
    /// The ones to evaluate with the parameters of the constructor.
    with_parameters: Vec<(VariableId, UnitId, ExprId)>,
}

/// The state between the initializers and the super call.
struct Generator {
    ready_engine: Option<Constant>,
    /// The evaluated constructor (`_constructor`), for the context messages.
    f: Option<FunctionElementId>,
    error: ErrorAt,
    k: ClassId,
    ty: TypeId,
    fields: Vec<(Field, Value)>,
    super_name: Option<SymbolId>,
    super_args: Option<(UnitId, Vec<ast::Argument>)>,
    super_positional_args: Vec<Value>,
    super_named_args: Vec<(SymbolId, Value)>,
    cxi: Ctx,
}

impl Generator {
    fn ready(r: Constant) -> Generator {
        Generator {
            ready_engine: Some(r),
            f: None,
            error: ErrorAt {
                unit: UnitId(0),
                span: Span { start: 0, end: 0 },
            },
            k: ClassId(0),
            ty: TypeId(0),
            fields: Vec::new(),
            super_name: None,
            super_args: None,
            super_positional_args: Vec::new(),
            super_named_args: Vec::new(),
            cxi: Ctx::simple(UnitId(0), LibraryId(0)),
        }
    }

    fn con_super_named(mut self, n: Vec<(SymbolId, Value)>) -> Generator {
        self.super_named_args = n;
        self
    }
}

/// Backs up from `i` over whitespace to byte `b` (inclusive), if it comes right before.
fn back_up_to(source: &[u8], i: usize, b: u8) -> usize {
    let mut j = i;
    while j > 0 && source[j - 1].is_ascii_whitespace() {
        j -= 1;
    }
    if j > 0 && source[j - 1] == b {
        j - 1
    } else {
        i
    }
}

/// Backs up from `i` over whitespace to one of the words (the first one that
/// matches).
fn back_up_word(source: &[u8], i: usize, words: &[&str]) -> usize {
    let mut j = i;
    while j > 0 && source[j - 1].is_ascii_whitespace() {
        j -= 1;
    }
    // `if (cond)`: skips the `(`.
    if j > 0 && source[j - 1] == b'(' {
        j -= 1;
        while j > 0 && source[j - 1].is_ascii_whitespace() {
            j -= 1;
        }
    }
    for p in words {
        let p = p.as_bytes();
        if j >= p.len() && &source[j - p.len()..j] == p {
            return j - p.len();
        }
    }
    i
}

/// The start of the `for` that encloses position `i` (the nearest `for`
/// before it).
fn for_start(source: &[u8], i: usize) -> usize {
    let mut j = i.min(source.len());
    let mut prof = 0i32;
    while j > 0 {
        j -= 1;
        match source[j] {
            b')' => prof += 1,
            b'(' => {
                if prof == 0 {
                    let mut k = j;
                    while k > 0 && source[k - 1].is_ascii_whitespace() {
                        k -= 1;
                    }
                    if k >= 3 && &source[k - 3..k] == b"for" {
                        let mut s = k - 3;
                        // `await for`
                        let mut w = s;
                        while w > 0 && source[w - 1].is_ascii_whitespace() {
                            w -= 1;
                        }
                        if w >= 5 && &source[w - 5..w] == b"await" {
                            s = w - 5;
                        }
                        return s;
                    }
                    return i;
                }
                prof -= 1;
            }
            _ => {}
        }
    }
    i
}

/// The declaration of a local constant.
#[derive(Debug, Clone, Copy)]
pub struct LocalConstant {
    name: Span,
    pub(super) initializer: Option<ExprId>,
}

impl From<&ast::Variable> for LocalConstant {
    fn from(v: &ast::Variable) -> Self {
        LocalConstant {
            name: v.name.span,
            initializer: v.initializer,
        }
    }
}

/// The local constants of a unit, by the name's offset.
fn constant_locals(a: &ast::Ast) -> HashMap<usize, LocalConstant> {
    (a.local_constants().into_iter())
        .flat_map(|list| &list.variables)
        .map(|v| (v.name.span.start, LocalConstant::from(v)))
        .collect()
}

/// The address of the storage of a value with parts, which its copies share.
fn shared_part(s: &InstanceState) -> Option<usize> {
    match s {
        InstanceState::List { elements, .. } | InstanceState::Set { elements, .. } => {
            Some(Rc::as_ptr(elements).addr())
        }
        InstanceState::Map { entries, .. } => Some(Rc::as_ptr(entries).addr()),
        InstanceState::Record { positional, .. } => Some(Rc::as_ptr(positional).addr()),
        InstanceState::Generic { fields, .. } => Some(Rc::as_ptr(fields).addr()),
        _ => None,
    }
}

/// The fields of a record, each with the type of its own in a record type; `None`
/// when the two have not the same fields. The positional ones come first.
fn same_shape<'v>(
    positional: &'v [Value],
    named: &'v [(SymbolId, Value)],
    types: &[TypeId],
    named_types: &[(SymbolId, TypeId)],
) -> Option<Vec<(&'v Value, TypeId)>> {
    if positional.len() != types.len() || named.len() != named_types.len() {
        return None;
    }
    let mut pairs: Vec<_> = positional.iter().zip(types.iter().copied()).collect();
    for (name, v) in named {
        let (_, t) = named_types.iter().find(|(n, _)| n == name)?;
        pairs.push((v, *t));
    }
    Some(pairs)
}

/// The name offsets of all formal parameters of a unit (functions,
/// constructors, function types and function-typed parameters).
fn parameter_offsets(a: &ast::Ast) -> HashSet<usize> {
    fn params(ps: &[ast::Parameter], s: &mut HashSet<usize>) {
        for p in ps {
            if let Some(n) = p.name {
                s.insert(n.span.start);
            }
            if let Some(f) = &p.function_parameters {
                params(f, s);
            }
        }
    }
    let mut s = HashSet::new();
    for f in a.functions.iter() {
        if let Some(ps) = &f.parameters {
            params(ps, &mut s);
        }
    }
    for m in a.members.iter() {
        if let ast::MemberKind::Constructor(k) = &m.kind {
            params(&k.parameters, &mut s);
        }
    }
    s
}

/// Whether a field of the mixin `m` makes the constructors that its
/// applications forward not `const`: an instance field in the compilers
/// (CFE), any field in the analyzer (`ConstructorElementImpl.isConst`).
fn field_forbids_const(program: &Program, table: &TypeTable, m: ClassId) -> bool {
    let mut fields = program.class(m).fields.iter();
    fields.any(|&f| !table.for_compile || !program.variable(f).static_)
}

/// Whether the mixin application `class` forwards a `const` constructor as
/// `const`: no mixin up to the class that declares it has a field.
pub(crate) fn forwards_const(program: &Program, table: &TypeTable, class: ClassId) -> bool {
    let mut current = Some(class);
    // At most one step per class, as `Program::constructors_class`: a class that is
    // its own superclass is an error that leaves the chain circular.
    for _ in 0..=program.classes.len() {
        let Some(k) = current.map(|c| program.class(c)) else {
            break;
        };
        if k.kind != ClassKind::MixinApplication {
            break;
        }
        let mut mixins = k.mixin_classes.iter();
        if mixins.any(|&m| field_forbids_const(program, table, m)) {
            return false;
        }
        current = k.supertype_class;
    }
    true
}
