//! The function the optimizer works on: SSA over nested regions.
//!
//! `dart2js` keeps a graph of basic blocks (`ssa/nodes.dart`) with, beside it, the
//! structure of the source (`HBlockInformation`), which it needs to write
//! JavaScript without `goto`. Here the structure is the graph: a region is a
//! sequence of nodes, and an `if`, a loop, a labelled block or a `try` is a node
//! that owns regions. What a region sees is what comes before the node that owns
//! it, so that the dominator tree is the nesting, and every pass that keeps the
//! nesting keeps a function that can be written.
//!
//! * A region ends with an exit ([`Op::is_exit`]). [`Op::Break`] leaves a
//!   structure, however deep, with a value for each of its [`Op::Phi`]s;
//!   [`Op::Continue`] starts the next iteration of a loop with a value for each
//!   of its [`Op::LoopParam`]s, whose first values are the inputs of the loop.
//! * The phis of a structure are the nodes right after it, in its region; the
//!   parameters of a loop are the first nodes of its body.
//! * The order of a region is the order of evaluation. A node without effects
//!   may be written where its value is used.

use crate::kernel::{Body, ConstId, DynamicKind, VarId};
use crate::value::Value;
use dartforge_elements::model::{FunctionElementId, UnitId, VariableId};
use dartforge_frontend::ast::BinaryOp;
use dartforge_intern::SymbolId;
use dartforge_types::table::TypeId;
use std::sync::Arc;

macro_rules! ids {
    ($($(#[$m:meta])* $name:ident),*) => {$(
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub u32);
        impl $name {
            pub fn index(self) -> usize {
                self.0 as usize
            }
        }
    )*};
}

ids!(
    /// A [`Node`] of a [`Graph`]; also the value it computes.
    NodeId,
    /// An entry of [`Graph::regions`].
    RegionId,
    /// An entry of [`Graph::cells`].
    CellId,
    /// An entry of [`Graph::calls`].
    CallId,
    /// An entry of [`Graph::sources`].
    SourceId
);

#[derive(Debug, Default)]
pub struct Graph {
    pub nodes: Vec<Node>,
    pub regions: Vec<Vec<NodeId>>,
    /// The structure each region belongs to; none for the entry.
    pub owners: Vec<Option<NodeId>>,
    pub cells: Vec<Cell>,
    pub calls: Vec<Call>,
    /// The function itself and, after it, one for each call written in place.
    pub sources: Vec<Source>,
}

/// The entry of a graph.
pub const ENTRY: RegionId = RegionId(0);

/// Where nodes come from: the names of a library are those of its unit.
#[derive(Debug, Clone)]
pub struct Source {
    pub body: Arc<Body>,
    pub unit: UnitId,
}

#[derive(Debug, Clone)]
pub struct Node {
    pub op: Op,
    pub inputs: Vec<NodeId>,
    pub region: RegionId,
    /// The static type in Dart.
    pub ty: TypeId,
    /// What the value may be.
    pub value: Value,
    pub source: SourceId,
    /// The local of the source it was assigned to, for the name.
    pub name: Option<SymbolId>,
}

/// A variable that stays one in JavaScript (`HLocalValue`): assigned and also
/// used by a closure or inside a `try`, whose exits the values do not follow.
#[derive(Debug, Clone, Copy)]
pub struct Cell {
    pub source: SourceId,
    pub var: VarId,
}

/// What a call calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Callee {
    /// Top-level function, static method, factory.
    Static(FunctionElementId),
    /// Method, operator, getter or setter, by the class of the first input.
    Instance(FunctionElementId),
    /// The same of the superclass; the first input is `this`.
    Super(FunctionElementId),
    /// Generative constructor.
    Constructor(FunctionElementId),
    /// A function value, the first input.
    Value,
    /// A member of a `dynamic` first input.
    Dynamic(SymbolId, DynamicKind),
    /// The `toString` of the parts of a string.
    Concat,
}

/// A call. The inputs are the receiver or function, when the callee has one,
/// the positional arguments and then the named ones.
#[derive(Debug, Clone)]
pub struct Call {
    pub callee: Callee,
    /// The reified type arguments.
    pub types: Vec<TypeId>,
    pub named: Vec<SymbolId>,
    /// The static type of each input where the call is written.
    pub input_types: Vec<TypeId>,
    /// An operator of the language, when the member is one.
    pub operator: Option<BinaryOp>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Op {
    // --- Values of the function ---------------------------------------------
    This,
    Param(VarId),
    /// A constant of the body of the source of the node.
    Constant(ConstId),
    Null,
    Bool(bool),

    // --- Results of structures ----------------------------------------------
    /// The `index`th value of the breaks that leave `of`.
    Phi {
        of: NodeId,
        index: u32,
    },
    LoopParam {
        of: NodeId,
        index: u32,
    },

    // --- Variables ----------------------------------------------------------
    /// Declares the cell, with a value or `null`.
    CellNew(CellId),
    CellGet(CellId),
    CellSet(CellId),

    // --- Memory -------------------------------------------------------------
    /// An instance field stored in the object: `[receiver]`.
    FieldGet(VariableId),
    /// `[receiver, value]`; the value of the node is not used.
    FieldSet(VariableId),
    StaticGet(VariableId),
    StaticSet(VariableId),

    // --- Calls --------------------------------------------------------------
    Call(CallId),
    /// A getter: `[receiver]` or nothing.
    Getter(CallId),
    /// `[receiver, value]` or `[value]`.
    Setter(CallId),

    // --- Operations ---------------------------------------------------------
    /// The runtime's `identical`: `===`, but true of `null` and `undefined`.
    Identical,
    /// The same when one of the two is not null: `===`.
    Same,
    IsNull,
    /// `==` of two non-null values by the operator of the first.
    Equals(FunctionElementId),
    Not,
    Is(TypeId),
    /// A cast that is checked: its value is the input, whose static type is in
    /// the call.
    As(TypeId, CallId),
    /// The input is one of the type here, by a test around it, a promotion or a
    /// cast that nobody checks (`HTypeKnown`): its value is the input. What only
    /// a value of the type has is read through it, and so stays inside what lets
    /// it have it. [`crate::opt::remove_known`] takes them out before the text.
    Known(TypeId),
    /// `e!`: its value is the input.
    NullCheck,
    /// A string from its parts, with their static types.
    Concat(CallId),

    // --- Iteration ----------------------------------------------------------
    /// `e.iterator` of a `for`-`in`, with the static type of `e`.
    Iterate(TypeId),
    /// `moveNext()` of an [`Op::Iterate`].
    MoveNext,
    /// `current` of an [`Op::Iterate`], once after each [`Op::MoveNext`].
    Current,

    // --- Structures ---------------------------------------------------------
    If {
        then: RegionId,
        otherwise: RegionId,
    },
    /// Its breaks are exits to after it.
    Block(RegionId),
    Loop(RegionId),
    /// The inputs of the catch region are the exception and the stack trace.
    Try {
        body: RegionId,
        catch: Option<RegionId>,
        finally: Option<RegionId>,
    },
    /// What a `catch` region receives: 0 the exception, 1 the stack trace.
    Caught(u32),
    /// The end of a `finally` region that completes.
    EndFinally,

    // --- Exits --------------------------------------------------------------
    Break(NodeId),
    Continue(NodeId),
    Return,
    Throw,
    /// Throws again what the `catch` region of the structure received.
    Rethrow(NodeId),
    /// Not reached: the node before it does not complete.
    Unreachable,
}

impl Op {
    pub fn is_exit(self) -> bool {
        matches!(
            self,
            Op::Break(_)
                | Op::Continue(_)
                | Op::Return
                | Op::Throw
                | Op::Rethrow(_)
                | Op::Unreachable
                | Op::EndFinally
        )
    }
    pub fn is_structure(self) -> bool {
        matches!(
            self,
            Op::If { .. } | Op::Block(_) | Op::Loop(_) | Op::Try { .. }
        )
    }
    /// The regions of a structure, in the order they may run.
    pub fn regions(self) -> impl Iterator<Item = RegionId> {
        let r = match self {
            Op::If { then, otherwise } => [Some(then), Some(otherwise), None],
            Op::Block(r) | Op::Loop(r) => [Some(r), None, None],
            Op::Try {
                body,
                catch,
                finally,
            } => [Some(body), catch, finally],
            _ => [None; 3],
        };
        r.into_iter().flatten()
    }
    /// Costs nothing where it is used: a name or a literal.
    pub fn is_free(self) -> bool {
        matches!(
            self,
            Op::This | Op::Param(_) | Op::Constant(_) | Op::Null | Op::Bool(_)
        )
    }
    /// The value is that of the first input.
    pub fn is_check(self) -> bool {
        matches!(self, Op::As(..) | Op::Known(_) | Op::NullCheck)
    }
}

/// The region of a node that is not in the graph: made after an exit, where
/// nothing runs. No region sees it.
pub const NOWHERE: RegionId = RegionId(u32::MAX);

/// Where a graph was ([`Graph::checkpoint`]).
#[derive(Debug, Clone, Copy)]
pub struct Checkpoint {
    nodes: usize,
    regions: usize,
    calls: usize,
    sources: usize,
    cells: usize,
    at: RegionId,
    length: usize,
}

impl Graph {
    pub fn node(&self, n: NodeId) -> &Node {
        &self.nodes[n.index()]
    }
    pub fn op(&self, n: NodeId) -> Op {
        self.nodes[n.index()].op
    }
    pub fn value(&self, n: NodeId) -> Value {
        self.nodes[n.index()].value
    }
    pub fn region(&self, r: RegionId) -> &[NodeId] {
        &self.regions[r.index()]
    }
    pub fn add_region(&mut self) -> RegionId {
        self.regions.push(Vec::new());
        self.owners.push(None);
        RegionId(self.regions.len() as u32 - 1)
    }
    /// Whether `r` is inside the region of `n`, or it: `n` is seen there.
    pub fn sees(&self, r: RegionId, n: NodeId) -> bool {
        self.is_within(r, self.node(n).region)
    }
    /// Whether `r` is `outer` or inside it.
    pub fn is_within(&self, mut r: RegionId, outer: RegionId) -> bool {
        while r != outer {
            match self.owners.get(r.index()).copied().flatten() {
                Some(o) => r = self.node(o).region,
                None => return false,
            }
        }
        true
    }
    /// What [`Self::rollback`] goes back to, when only `at` grew of what exists.
    pub fn checkpoint(&self, at: RegionId) -> Checkpoint {
        Checkpoint {
            nodes: self.nodes.len(),
            regions: self.regions.len(),
            calls: self.calls.len(),
            sources: self.sources.len(),
            cells: self.cells.len(),
            at,
            length: self.region(at).len(),
        }
    }
    pub fn rollback(&mut self, c: Checkpoint) {
        self.nodes.truncate(c.nodes);
        self.regions.truncate(c.regions);
        self.owners.truncate(c.regions);
        self.calls.truncate(c.calls);
        self.sources.truncate(c.sources);
        self.cells.truncate(c.cells);
        self.regions[c.at.index()].truncate(c.length);
        // What a loop around it left before itself.
        let mut r = c.at;
        while let Some(owner) = self.owners[r.index()] {
            r = self.nodes[owner.index()].region;
            if let Op::Loop(_) = self.op(owner) {
                self.regions[r.index()].retain(|n| n.index() < c.nodes);
            }
        }
    }
    /// The value behind the checks around it.
    pub fn unchecked(&self, mut n: NodeId) -> NodeId {
        while self.op(n).is_check() {
            n = self.node(n).inputs[0];
        }
        n
    }
    /// How many inputs each node is.
    pub fn uses(&self) -> Vec<u32> {
        let mut uses = vec![0; self.nodes.len()];
        for r in &self.regions {
            for &n in r {
                for i in &self.node(n).inputs {
                    uses[i.index()] += 1;
                }
            }
        }
        uses
    }
}

impl Callee {
    /// The member it names.
    pub fn function(self) -> Option<FunctionElementId> {
        match self {
            Callee::Static(f) | Callee::Instance(f) | Callee::Super(f) | Callee::Constructor(f) => {
                Some(f)
            }
            Callee::Value | Callee::Dynamic(..) | Callee::Concat => None,
        }
    }
    /// The first input is not an argument.
    pub fn has_receiver(self) -> bool {
        !matches!(self, Callee::Static(_) | Callee::Constructor(_))
    }
}
