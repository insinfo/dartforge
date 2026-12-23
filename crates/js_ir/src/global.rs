//! What the global inference tells the optimizer (`inferrer/types.dart`,
//! `js_backend/inferred_data.dart`, `js_backend/field_analysis.dart`). Every
//! answer holds for all executions of the closed program; "not known" is always
//! a right answer, and is what [`NoInference`] gives.

use crate::effects::SideEffects;
use crate::kernel::{ExprId, FuncId, Member, Owner, VarId};
use crate::value::Value;
use dartforge_elements::model::{FunctionElementId, VariableId};
use dartforge_frontend::text::DartStr;
use dartforge_intern::SymbolId;

/// `GlobalTypeInferenceResults`. `None` is "no more than the declared type".
///
/// What the inference gives is narrowed by the declared type where the program
/// is sure to have it: a read of a field (`_narrowType`,
/// `type_graph_nodes.dart:633`) and the result of a call. The value a parameter
/// receives is **not** ([`GlobalInference::parameter`]).
pub trait GlobalInference: Sync {
    /// `resultOfMember(field).type`: every value the field ever has, `null` and
    /// the late sentinel included when some read may see them.
    fn field(&self, field: VariableId) -> Option<Value>;
    /// `resultOfMember(function).returnType`: of the value the call gives (the
    /// `Future` of an `async` function).
    fn returned(&self, function: FunctionElementId) -> Option<Value>;
    /// `resultOfParameter`: every value a parameter has on entry, defaults
    /// included. `function` 0 is the member itself.
    ///
    /// It is `ParameterTypeInformation.checkedType`
    /// (`type_graph_nodes.dart:966-998`). Where the member checks its parameters
    /// (`getParameterCheckPolicy` is not trusted: `-O1`, `-O2`,
    /// `parameter:check`), this is the union of the arguments, *not* intersected
    /// with the declared type: a value out of the declared type is what makes the
    /// entry check needed, and only after the check may the body assume the
    /// type. Where it does not check them (`-O3`, `-O4`, `parameter:trust`), it
    /// is intersected, and the body assumes the type with nothing to verify it:
    /// what `dart2js` does, unsound for a program with a type error.
    fn parameter(&self, owner: Owner, function: FuncId, var: VarId) -> Option<Value>;
    /// The field of a closure or of a box: every value of a variable that a
    /// closure sees. `None` for a variable that no closure sees.
    fn captured(&self, owner: Owner, var: VarId) -> Option<Value>;
    /// `typeOfReceiver`, and the type of a list, set, map or record literal: the
    /// value of the expression, by its node in the body of `owner`.
    fn expression(&self, owner: Owner, e: ExprId) -> Option<Value>;
    /// `throwsAlways`: a call never completes.
    fn throws_always(&self, function: FunctionElementId) -> bool;
    /// `isCalledOnce`: one call in the whole program, outside a loop.
    fn called_once(&self, function: FunctionElementId) -> bool;
    /// `InferredData.getSideEffectsOfElement`.
    fn effects(&self, function: FunctionElementId) -> SideEffects;
    /// `InferredData.getSideEffectsOfSelector`: of a virtual call that reaches
    /// `target` or what overrides it.
    fn virtual_effects(&self, target: Member) -> SideEffects;
    /// `getCannotThrow`.
    fn cannot_throw(&self, function: FunctionElementId) -> bool;
    /// `JFieldAnalysis`.
    fn field_data(&self, field: VariableId) -> FieldData;
    fn refinements(&self) -> &Refinements;
}

/// `FieldAnalysisData`, and `closedWorld.fieldNeverChanges`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FieldData {
    /// Not written after the initializers of the constructor (instance) or after
    /// its first initialization (static): a value read once is valid for good.
    pub never_changes: bool,
    /// Never read: the writes are only their value.
    pub never_read: bool,
}

/// The entries of [`crate::value::Refinement`]; entry 0 is nothing.
///
/// A refinement speaks of the arrays (`Container`), the objects (`Set`, `Map`)
/// or the records of the value that has it; beside them the value has at most
/// `null` and the sentinel.
#[derive(Debug, Default)]
pub struct Refinements(pub Vec<RefinementData>);

/// The names of a record: how many positional fields it has, and the named ones
/// sorted by text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RecordShape {
    pub positional: u32,
    pub names: Box<[SymbolId]>,
}

impl RecordShape {
    pub fn field_count(&self) -> usize {
        self.positional as usize + self.names.len()
    }
    /// `indexOfGetterName`: `$1` is the first positional field.
    pub fn index_of_getter(&self, name: SymbolId, text: &str) -> Option<usize> {
        if let Some(i) = self.names.iter().position(|n| *n == name) {
            return Some(self.positional as usize + i);
        }
        let digits = text.strip_prefix('$')?;
        let position = digits.parse::<u32>().ok()?;
        // `$01` and `$+1` are names, not positions.
        (position >= 1 && position <= self.positional && position.to_string() == digits)
            .then(|| position as usize - 1)
    }
}

/// `AllocationTypeMask.allocationNode`: the literal or the call that creates the
/// value, as the inference numbers them. 0 is not known: the values of more than
/// one place.
pub type Allocation = u32;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RefinementData {
    None,
    /// `ValueTypeMask` of a string: the one string the value is.
    Text(DartStr),
    /// `ContainerTypeMask`: a list.
    Container {
        allocation: Allocation,
        element: Value,
        length: Option<u32>,
    },
    /// `SetTypeMask`.
    Set {
        allocation: Allocation,
        element: Value,
    },
    /// `MapTypeMask`; `DictionaryTypeMask` when it has `entries`: every key is a
    /// string, and `entries` (sorted by key) has the value of each one the map
    /// may have. A key it does not have is not in the map.
    Map {
        allocation: Allocation,
        key: Value,
        value: Value,
        entries: Option<Box<[(DartStr, Value)]>>,
    },
    /// `RecordTypeMask`: positional fields, then named ones in the order of the
    /// shape.
    Record {
        shape: RecordShape,
        fields: Box<[Value]>,
    },
}

impl Refinements {
    pub fn get(&self, v: Value) -> &RefinementData {
        self.0
            .get(v.refinement.0 as usize)
            .unwrap_or(&RefinementData::None)
    }
}

/// `TrivialGlobalTypeInferenceResults`: only the declared types.
#[derive(Debug, Default)]
pub struct NoInference(Refinements);

impl GlobalInference for NoInference {
    fn field(&self, _: VariableId) -> Option<Value> {
        None
    }
    fn returned(&self, _: FunctionElementId) -> Option<Value> {
        None
    }
    fn parameter(&self, _: Owner, _: FuncId, _: VarId) -> Option<Value> {
        None
    }
    fn captured(&self, _: Owner, _: VarId) -> Option<Value> {
        None
    }
    fn expression(&self, _: Owner, _: ExprId) -> Option<Value> {
        None
    }
    fn throws_always(&self, _: FunctionElementId) -> bool {
        false
    }
    fn called_once(&self, _: FunctionElementId) -> bool {
        false
    }
    fn effects(&self, _: FunctionElementId) -> SideEffects {
        SideEffects::ALL
    }
    fn virtual_effects(&self, _: Member) -> SideEffects {
        SideEffects::ALL
    }
    fn cannot_throw(&self, _: FunctionElementId) -> bool {
        false
    }
    fn field_data(&self, _: VariableId) -> FieldData {
        FieldData::default()
    }
    fn refinements(&self) -> &Refinements {
        &self.0
    }
}
