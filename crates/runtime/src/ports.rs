// Native runtime: ports (`RawReceivePort`/`SendPort`) and the isolate's
// message queue — the VM's `PortMap`/`MessageHandler` (`runtime/vm/port.cc`,
// `message_handler.cc`).
//
// * A port is a global id (never 0). The global registry says who it
//   belongs to: an isolate's queue (a thread) or a runtime service
//   (the native ports, like the IOService one), which receives the message on
//   the sender's thread.
// * Sending copies the message into a portable graph (`Graph`), which the
//   destination materializes in its own heap. This is the VM semantics
//   (`object_graph_copy.cc`): what is mutable is copied; what is
//   deeply immutable and permanent goes by identity — the image's static
//   objects (the `bool` boxes, the AOT string literals)
//   in any isolate of the process; constants, enums, top-level tear-offs and
//   heap strings when the message stays in the same isolate.
// * The graph copies blocks of the object space by body format
//   (docs/NATIVO-ESPACO-UNIFICADO.md §2.12): `INSTANCE` field by field with the
//   reference bit; `REFS` by word 0 and the references; `RAW` raw,
//   except what points into itself or outside the heap (typed list,
//   view, attachment), which the destination rebuilds.
// * The isolate's queue keeps (port, graph, arrival). The event loop
//   (`events.rs`) serves timers and messages in arrival order — in the VM the
//   timer is also a message —, and drains the microtasks after
//   each one.
// * Dispatch calls the overlay's `_RawReceivePort._dispatch` (the
//   VM's `_handleMessage`), which reads the current port and message.
// * The isolate lives while it has an open port with `keepIsolateAlive`.

/// A word inside a portable graph (a reference or the bits of a
/// scalar field, at the destination).
#[derive(Clone, Copy, Debug)]
enum GValue {
    /// A word that does not point to the heap: `null`, a `Smi` in a `Ref`
    /// position, or the bits of a scalar field.
    Word(i64),
    /// Node `i` of the graph.
    No(usize),
    /// A static object of the image (`PERMANENT`): the same address in every
    /// isolate of the process, never collected nor written.
    Static(i64),
    /// An object of the source heap that the VM shares ([`shared_in_the_vm`]), passed by
    /// identity (only when source and destination are the same isolate).
    Same(i64),
    /// A canonical constant, by the generated getter that produces it: the destination
    /// receives its own canonical instance (the VM's isolate group
    /// shares constants; here each isolate has its own, and `identical`
    /// still holds between them).
    Constant(usize),
    /// The canonical tear-off of a top-level function, by code, with the typed
    /// body, the ABI and the RTI metadata (the function type) of the source
    /// closure: a destination that does not have the tear-off yet creates it identically — before,
    /// it was born without a type (`runtimeType` `Function`) and the `as Stream
    /// Function(Stream, dynamic)` of `StreamIsolate` in new_sali/backend
    /// failed in the new isolate (docs/NATIVO-PROJETOS-REAIS.md, C11). Type
    /// ids belong to the process (`types.rs`).
    TearOff {
        code: i64,
        typed_one: i64,
        abi: i64,
        metadata: u32,
    },
}

/// A graph node: a block of the object space copied by format, with the
/// references replaced by `GValue`.
#[derive(Clone, Debug)]
enum GNode {
    /// An `INSTANCE` object (of the program, or of the runtime: `_GrowableList`,
    /// `_Closure`, `_Contexto`, `_Celula`, `_SendPort`…): the class and the fields,
    /// with the reference bit of each.
    Instance {
        cid: i32,
        fields: Vec<(GValue, bool)>,
    },
    /// A `REFS` body (general `_List`/`_ImmutableList`, `_Record`): word 0
    /// (the length or the shape) and the references.
    Refs {
        cid: i32,
        word0: i64,
        refs: Vec<GValue>,
    },
    /// A compact `_List`/`_ImmutableList` (`RAW` with `ELEMENT`): the
    /// raw elements (`i64`, `f64` bits or 0/1).
    Compact {
        cid: i32,
        shape: crate::lists::Element,
        elements: Vec<i64>,
    },
    /// A `RAW` body with no pointer into itself nor outside the heap
    /// (`_Mint`, `_Double`, SIMD): the words and the `flags`, copied raw.
    RawHandle {
        cid: i32,
        flags: u8,
        words: Box<[i64]>,
    },
    /// A string (the canonical form is rebuilt at the destination). Beside it, in the place of
    /// the type, the mark that it has in every isolate ([`crate::heap::Heap::share_text`]).
    Text(Text),
    /// A string that the heap of each isolate keeps once, by its units
    /// (`Heap::string_literal`): a literal of the code that has no static objects.
    Literal(Text),
    /// The accumulator of a `StringBuffer` (`_AcumuladorDeTexto`, `ATTACHMENT`): the
    /// units, which live outside the heap.
    Accumulator(Vec<u16>),
    /// The program of a `RegExp` (`_ProgramaDeRegExp`, `ATTACHMENT`): the pattern and the
    /// options, recompiled at the destination (`regexp.rs`).
    ReProgram {
        source: Vec<u16>,
        options: [bool; 4],
        recompile: fn(&[u16], [bool; 4]) -> i64,
    },
    /// An internal or external (`EXTERNAL`) typed list: the bytes, copied
    /// into an internal one at the destination (the VM copies the external one to new memory,
    /// `object_graph_copy.cc`).
    Typed { ty: u8, bytes: Vec<u8> },
    /// A view: the base (copied) and the offset; the data address is
    /// recomputed at the destination.
    View {
        cid: i32,
        base: GValue,
        offset: usize,
        len: usize,
    },
    /// A runtime object with one integer field coming from outside the heap
    /// (`SendPort`, `Capability` from C): the class is the one at position `pos` of the
    /// fixed cids (`layout::cid`, `_SendPort`/`_Capability`).
    FromRuntime { cid: i32, id: i64 },
}

impl GNode {
    /// The edges of the node.
    fn values_mut(&mut self) -> Vec<&mut GValue> {
        match self {
            GNode::Instance { fields, .. } => fields.iter_mut().map(|(v, _)| v).collect(),
            GNode::Refs { refs, .. } => refs.iter_mut().collect(),
            GNode::View { base, .. } => vec![base],
            GNode::Compact { .. }
            | GNode::RawHandle { .. }
            | GNode::Text(_)
            | GNode::Literal(_)
            | GNode::Accumulator(_)
            | GNode::ReProgram { .. }
            | GNode::Typed { .. }
            | GNode::FromRuntime { .. } => Vec::new(),
        }
    }
}

impl GNode {
    /// Visits the nodes that the node holds.
    fn visit_held(&self, visit: &mut dyn FnMut(usize)) {
        let mut value = |v: &GValue| {
            if let GValue::No(i) = *v {
                visit(i);
            }
        };
        match self {
            GNode::Instance { fields, .. } => fields.iter().for_each(|(v, _)| value(v)),
            GNode::Refs { refs, .. } => refs.iter().for_each(value),
            GNode::View { base, .. } => value(base),
            _ => {}
        }
    }
}

/// A copied message: the nodes (with the RTI metadata of each) and the root.
#[derive(Clone)]
pub struct Graph {
    nodes: Vec<(GNode, i64)>,
    root: GValue,
    /// The source isolate (queue id): `GValue::Same` is only valid there.
    origin: u64,
    /// In a message to another isolate, the types (RTI) of the nodes: the
    /// metadata of each node (`1 + type`) is then `1 + index` in this table
    /// (0 = no type), because type ids are per isolate.
    types: Option<MessageTypes>,
    /// In a message to another isolate, the method table of each class
    /// of the objects (registered in the isolate when the first object of the
    /// class is created; an object that arrives in a message does not go through there).
    tables: Vec<(i64, MethodTable)>,
    /// The `late` fields and captured variables already written, which the heap
    /// keeps outside the objects (`Heap::late_initialized`): the node and the index.
    lates: Vec<(usize, i64)>,
    /// The nodes that are constant instantiations of static functions (`f<int>`,
    /// `C<int>.new`), with the function and the type arguments: the destination has its
    /// own, or this copy becomes it ([`canonical_tearoff`]).
    instantiations: Vec<(usize, (i64, i64))>,
    /// The other objects that the isolates of the VM share ([`shared_in_the_vm`]), by node,
    /// with the number that each has in every isolate: a destination that has the object takes
    /// it, and not a copy ([`crate::heap::Heap::share_object`]).
    shared: Vec<(usize, u64)>,
    /// What the weak objects hold, which the heap also keeps outside them.
    weak: Vec<WeakEdge>,
    /// The identity hashes already read of the objects that are the same in the destination:
    /// in the last message of `Isolate.exit` all of them, and the constants it reaches; in a
    /// copy those that the isolates of the VM share ([`shared_in_the_vm`]), and all when the
    /// hash code of a key may read one ([`Reached::a_key_reads_identity_hashes`]).
    hashes: Vec<(GValue, u32)>,
    /// The last message of `Isolate.exit`: its objects are the same ones in the destination.
    moved: bool,
    /// The layout epoch of the heap that the nodes came from
    /// ([`crate::heap::Heap::layout_epoch`]).
    epoch: u64,
}

/// What a weak object of a message holds. In a copy only an object that something else of the
/// message reaches counts, as in the VM (`runtime/vm/object_graph_copy.cc`): a target or a key
/// that the isolates share, which no message copies, is left out like a dead one. The last
/// message of `Isolate.exit` takes all of them.
#[derive(Clone, Copy, Debug)]
enum WeakEdge {
    /// The `WeakReference` of a node and its target.
    Target(usize, GValue),
    /// The `_WeakProperty` (an entry of an `Expando`) of a node, its key and its value.
    Entry(usize, GValue, GValue),
}

/// Why a message cannot be sent.
pub struct IllegalMessage {
    /// The object that does not go.
    pub object: i64,
    /// What `SendPort.send` and the other copies say.
    pub text: String,
    /// What `Isolate.exit` says of the object: it only checks the message, and the VM has
    /// another text there.
    pub at_exit: Option<String>,
}

/// Where the objects of a message go.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Carry {
    /// To this same isolate, which shares what cannot change.
    Share,
    /// To another isolate.
    Copy,
    /// To the control port of an isolate, this one or another. The VM writes such a message out
    /// as one that leaves the isolate group: it shares only the constants and the types.
    Control,
    /// To another isolate, from one that ends (`Isolate.exit`): no copy can be told from the
    /// object, which the VM hands over.
    Move,
    /// To a native port, whose handler has no heap: a constant goes by its contents too.
    Native,
}

/// Whether the isolates of the VM share object `h`, which no message copies then
/// (`CanShareObject`, `runtime/vm/object_graph_copy.cc`): a constant, a type, a function, a
/// closure without variables, a string, a vector, and the objects of the classes that
/// cannot change.
fn shared_in_the_vm(heap: &Heap, h: i64) -> bool {
    let class = i64::from(heap.class(h));
    heap.is_permanent(h)
        || heap.is_string(h)
        || class == TYPE_CLASS
        || IMMUTABLE.with(|i| i.borrow().contains(&class))
        || crate::layout::cid::is_simd(heap.class(h))
        || canonical_tearoff(heap, h).is_some()
        || heap
            .closure(h)
            .is_some_and(|c| holds_no_variable(heap, c.context))
}

/// Whether the `context` of a closure has no variable of the program: there is none, or only
/// the type arguments of the functions around it ([`crate::layout::NO_VARIABLE`]).
fn holds_no_variable(heap: &Heap, (context, is_ref): (i64, bool)) -> bool {
    use crate::layout::{NO_VARIABLE, cid, is_object};
    if context == 0 {
        return true;
    }
    let of_functions = is_ref
        && is_object(context)
        && !heap.is_static(context)
        && heap.class(context) == cid::CONTEXT;
    of_functions
        && heap
            .object(context)
            .is_some_and(|o| o.len() == 2 && o.get(1) == Some((NO_VARIABLE, false)))
}

/// Whether no message carries object `h`.
fn is_unsendable(heap: &Heap, h: i64) -> bool {
    let header = heap.header(h);
    header.flags & crate::layout::flags::FORMAT == crate::layout::flags::INSTANCE
        && NOT_SENDABLE.with(|n| {
            n.borrow()
                .get(&i64::from(header.class_id))
                .is_some_and(|u| {
                    let first = || heap.object(h).and_then(|o| o.first()).map_or(0, |f| f.0);
                    !u.while_active || first() != 0
                })
        })
}

/// The refusal of a message for object `h` ([`is_unsendable`]).
fn refusal(h: i64) -> IllegalMessage {
    let class = HEAP.with(|heap| i64::from(heap.borrow().class(h)));
    NOT_SENDABLE.with(|n| {
        let n = n.borrow();
        let u = &n[&class];
        IllegalMessage {
            object: h,
            text: format!("Illegal argument in isolate message: {}", u.text),
            at_exit: Some(u.at_exit.clone()),
        }
    })
}

/// When the walk over a message takes what a closure holds. A program sees the level of an
/// object ([`copy_to_graph`]), and expects the variables of a closure two levels below it
/// and the receiver of a tear-off right below, whatever the closure holds them in.
#[derive(Clone, Copy, PartialEq)]
enum Held {
    /// At its turn, as what any other object holds.
    AtItsTurn,
    /// With the closure: the context of the tear-off of a method, and that of an
    /// instantiation with the closure that it instantiates.
    Now,
    /// One turn later: the variable itself, without a context.
    Later,
}

fn held_by_closure(heap: &Heap, h: i64) -> Held {
    use crate::layout::cid;
    let Some(c) = heap.closure(h) else {
        return Held::AtItsTurn;
    };
    let (x, is_ref) = c.context;
    if !is_ref || !crate::layout::is_object(x) || heap.is_static(x) {
        return Held::AtItsTurn;
    }
    match heap.class(x) {
        cid::CONTEXT if is_method_tearoff(c.code) || instantiation_parts(heap, &c).is_some() => {
            Held::Now
        }
        // The cell of the only variable is in the place of the context.
        cid::CONTEXT | cid::CELL => Held::AtItsTurn,
        _ => Held::Later,
    }
}

/// What the walk finds when a context that a program expects would have its turn.
enum Later {
    /// What a closure holds without a context ([`Held::Later`]): the node of the closure and
    /// the value.
    Value(usize, i64),
    /// The variables of the next scope out of a closure: the node of its context, the context
    /// and the first bit of its word ([`crate::layout::scopes_word`]) for that scope.
    Scope(usize, i64, u32),
}

/// The scopes of the variables in `h`, an object of any class ([`crate::layout::scopes_word`]);
/// 0 when they are of one.
fn scopes_of(heap: &Heap, h: i64) -> u32 {
    if heap.class(h) != crate::layout::cid::CONTEXT {
        return 0;
    }
    let object = heap.object(h).expect("live context");
    match object.get(object.len().wrapping_sub(1)) {
        Some((word, false)) => crate::layout::scopes_in(word),
        _ => 0,
    }
}

/// What the walk over a message reached.
struct Reached {
    carry: Carry,
    /// The node of each object.
    map: crate::hash::HashMap<i64, usize>,
    /// The objects found, in the order of their nodes; 0 for one that was filled when it was
    /// found ([`Reached::now`]).
    found: Vec<i64>,
    /// What closures hold that is found later, each with the index in `found` that it comes
    /// before.
    later: std::collections::VecDeque<(usize, Later)>,
    /// The last object found that no message carries.
    refused: Option<i64>,
    nodes: Vec<(GNode, i64)>,
    /// What [`Carry::Move`] reached and goes without a node: the constants and the functions.
    shared: crate::hash::HashMap<i64, GValue>,
    /// As in [`Graph`].
    types: Option<MessageTypes>,
    lates: Vec<(usize, i64)>,
    instantiations: Vec<(usize, (i64, i64))>,
    weak: Vec<WeakEdge>,
    /// The classes of the copied objects, in every format: an isolate that never made a
    /// `ByteData` view has no methods for one either.
    classes: std::collections::BTreeSet<i64>,
    /// The `TransferableTypedData` that the message empties.
    transferred: Vec<i64>,
    /// The `WeakReference`s of a copy: the node and the target.
    references: Vec<(usize, i64)>,
    /// The entries whose key nothing reached yet: the node, the key and the value.
    waiting: Vec<(usize, i64, i64)>,
}

impl Reached {
    /// The word `h` (in a `Ref` position) in the graph: immediate, static, by
    /// identity, canonical, or the object's node (reserved now and filled
    /// when the turn of `h` in `found` comes, at the same index).
    fn value(&mut self, heap: &Heap, h: i64) -> GValue {
        if !crate::layout::is_object(h) {
            return GValue::Word(h);
        }
        if heap.is_static(h) {
            return GValue::Static(h);
        }
        if self.carry == Carry::Share {
            if shared_in_the_vm(heap, h) {
                return GValue::Same(h);
            }
        } else if self.carry != Carry::Native
            && let Some(g) = heap.constant_getter(h)
        {
            return self.without_node(h, GValue::Constant(g));
        } else if let Some(c) = heap.tearoff_code(h) {
            let (typed_one, abi) = heap.closure(h).map_or((0, 0), |f| (f.typed_one, f.abi));
            return self.without_node(
                h,
                GValue::TearOff {
                    code: c,
                    typed_one,
                    abi,
                    metadata: heap.header(h).metadata,
                },
            );
        }
        let c = *heap.header(h);
        // A native attachment the graph does not know how to copy (only the
        // `StringBuffer` accumulator and the `RegExp` program have a copy) arrives as `null`.
        if c.flags & crate::layout::flags::ATTACHMENT != 0
            && c.class_id != crate::layout::cid::STRING_ACCUMULATOR
            && c.class_id != crate::layout::cid::REGEXP_PROGRAM
        {
            return GValue::Word(0);
        }
        if let Some(&i) = self.map.get(&h) {
            return GValue::No(i);
        }
        // A copy refuses an object where it finds it, and `Isolate.exit`, which only checks
        // the message, at its turn.
        if self.carry != Carry::Move && is_unsendable(heap, h) {
            self.refused = Some(h);
            return GValue::Word(0);
        }
        let i = self.nodes.len();
        self.map.insert(h, i);
        // Reserves the node; the content is filled when the turn of `h` comes.
        self.nodes.push((GNode::Accumulator(Vec::new()), 0));
        self.found.push(h);
        GValue::No(i)
    }

    /// `h` is `value` in the graph.
    fn without_node(&mut self, h: i64, value: GValue) -> GValue {
        if self.carry == Carry::Move {
            self.shared.insert(h, value);
        }
        value
    }

    /// [`Reached::value`] of an object that adds no level: what it holds is found now,
    /// and not at its turn. `instantiation`: `h` is the context of one.
    fn now(&mut self, heap: &Heap, h: i64, instantiation: bool) -> GValue {
        let i = self.found.len();
        let value = self.value(heap, h);
        if self.found.len() > i {
            self.found[i] = 0;
            self.fill(heap, i, h, instantiation);
        }
        value
    }

    /// Fills node `i`, of object `h`, and finds what the object holds.
    fn fill(&mut self, heap: &Heap, i: usize, h: i64, instantiation: bool) {
        use crate::layout::cid;
        let class = heap.class(h);
        if !matches!(self.carry, Carry::Share | Carry::Native) {
            self.classes.insert(i64::from(class));
        }
        let held = if class == cid::CLOSURE {
            held_by_closure(heap, h)
        } else {
            Held::AtItsTurn
        };
        let scopes = scopes_of(heap, h) != 0;
        let mut no = block_node(heap, h, &mut |x| match held {
            Held::Now => {
                let parts = heap.closure(h).and_then(|c| instantiation_parts(heap, &c));
                self.now(heap, x, parts.is_some())
            }
            Held::Later => {
                self.later.push_back((self.found.len(), Later::Value(i, x)));
                GValue::Word(0)
            }
            // `scope`, below.
            Held::AtItsTurn if scopes => GValue::Word(0),
            Held::AtItsTurn if class == cid::CONTEXT => self.captured(heap, x, instantiation),
            Held::AtItsTurn => self.value(heap, x),
        });
        if let GNode::Instance { cid, fields } = &mut no
            && let Some((text @ GValue::Same(_), _)) = fields.first_mut()
            && let GValue::Same(buffer) = *text
            && heap.is_string(buffer)
            && WRITES_ITS_TEXT.with(|w| w.borrow().contains(&i64::from(*cid)))
        {
            *text = GValue::No(self.nodes.len());
            self.nodes
                .push((block_node(heap, buffer, &mut GValue::Word), 0));
            self.found.push(0);
        }
        // The mark of an initializer that is running (an index below -1) stays: it
        // does not run in the copy.
        if let GNode::Instance { cid, fields } = &no {
            let written = heap
                .late_indices(*cid, fields.len())
                .filter(|&k| heap.late_initialized((h, k)));
            self.lates.extend(written.map(|k| (i, k)));
        }
        if let Some(key) = canonical_tearoff(heap, h) {
            self.instantiations.push((i, key));
        }
        let mut meta = heap.metadata(h);
        if let Some(t) = &mut self.types {
            // The metadata is `1 + type` (0 = no type, `types.rs`).
            if meta != 0 {
                meta = 1 + t.export(meta - 1);
            }
            // A `Type` object carries the type through the message table.
            if let GNode::Instance { cid, fields } = &mut no
                && i64::from(*cid) == TYPE_CLASS
                && let Some((GValue::Word(id), _)) = fields.first().copied()
            {
                fields[0] = (GValue::Word(t.export(id)), false);
            }
        }
        self.nodes[i] = (no, meta);
        if scopes {
            self.scope(heap, i, h, 0);
        }
        self.fill_weak(heap, i, h);
    }

    /// [`Reached::value`] of what a context holds: a cell adds no level, nor does the closure
    /// in the context of an instantiation.
    fn captured(&mut self, heap: &Heap, x: i64, instantiation: bool) -> GValue {
        use crate::layout::cid;
        let inner = crate::layout::is_object(x)
            && !heap.is_static(x)
            && (heap.class(x) == cid::CELL || instantiation && heap.class(x) == cid::CLOSURE);
        if inner {
            self.now(heap, x, false)
        } else {
            self.value(heap, x)
        }
    }

    /// Finds the variables of one scope that the context `h`, of node `i`, holds: from the
    /// bit `from` of its word on. Those of the next scope out come one turn later.
    fn scope(&mut self, heap: &Heap, i: usize, h: i64, from: u32) {
        let object = heap.object(h).expect("live context");
        let (positions, next) = crate::layout::turn(scopes_of(heap, h), from, object.len());
        if let Some(next) = next {
            self.later
                .push_back((self.found.len(), Later::Scope(i, h, next)));
        }
        for k in positions {
            let (x, is_ref) = object.field(k);
            if is_ref {
                let value = self.captured(heap, x, false);
                if let GNode::Instance { fields, .. } = &mut self.nodes[i].0 {
                    fields[k].0 = value;
                }
            }
        }
    }

    /// What `h`, the object of node `i`, holds weakly.
    fn fill_weak(&mut self, heap: &Heap, i: usize, h: i64) {
        if self.carry == Carry::Move {
            if let Some(&target) = heap.weak_refs.get(&h).filter(|&&target| target != 0) {
                let target = self.value(heap, target);
                self.weak.push(WeakEdge::Target(i, target));
            }
            if let Some(&(key, value)) = heap.ephemerons.get(&h).filter(|(key, _)| *key != 0) {
                let key = self.value(heap, key);
                let value = self.value(heap, value);
                self.weak.push(WeakEdge::Entry(i, key, value));
            }
            return;
        }
        if let Some(&target) = heap.weak_refs.get(&h) {
            self.references.push((i, target));
        }
        if let Some(&(key, value)) = heap.ephemerons.get(&h)
            && crate::layout::is_object(key)
            && !shared_in_the_vm(heap, key)
        {
            self.waiting.push((i, key, value));
        }
    }

    /// Takes the turns of all that was found, from index `i` of `found`.
    fn walk(&mut self, heap: &Heap, mut i: usize) -> Result<(), IllegalMessage> {
        loop {
            if self.later.front().is_some_and(|(before, _)| *before == i) {
                match self.later.pop_front().expect("the front").1 {
                    Later::Value(closure, x) => {
                        let value = self.value(heap, x);
                        if let GNode::Instance { fields, .. } = &mut self.nodes[closure].0 {
                            fields[1].0 = value;
                        }
                    }
                    Later::Scope(context, h, from) => self.scope(heap, context, h, from),
                }
            } else {
                let Some(&h) = self.found.get(i) else {
                    return Ok(());
                };
                if h != 0 {
                    self.check(heap, h)?;
                    self.fill(heap, i, h, false);
                }
                i += 1;
            }
            // All that the object holds was found: the last refusal counts.
            if let Some(h) = self.refused {
                return Err(refusal(h));
            }
        }
    }

    /// Whether the hash code of a key of this message may come from an identity hash in
    /// another way than the key being a key by identity. The copies take the identity hashes
    /// along then, so that the index a table came with stays right:
    ///
    /// * an entry of a `HashMap` keeps the hash code of its key, and a table with functions of
    ///   the program its index: nothing makes them again;
    /// * a `_Map` and a `_Set` are indexed again ([`redo_copied_indices`]), but the `hashCode`
    ///   of a key can read a table that still waits for its turn, or its own.
    ///
    /// In any other message a copy has a hash of its own, as in the VM: many copies of one
    /// object, kept in one table, must not collide.
    fn a_key_reads_identity_hashes(&self, heap: &Heap) -> bool {
        // Those whose hash code counts, and those that only count by what they hold.
        let (mut pending, mut own) = (Vec::new(), Vec::new());
        HASHES.with(|t| {
            let t = t.borrow();
            let mut last = (0, None);
            for (no, _) in &self.nodes {
                let GNode::Instance { cid, fields } = no else {
                    continue;
                };
                if last.0 != *cid {
                    last = (*cid, t.get(&i64::from(*cid)).copied());
                }
                match last.1 {
                    Some(Hashes::IndexedAgain(step)) => {
                        own.extend(self.keys(fields, step).filter(|&k| match &self.nodes[k].0 {
                            GNode::Instance { cid, .. } => {
                                *cid as u32 >= crate::layout::SHAPE_BASE_ID
                                    || t.get(&i64::from(*cid)) == Some(&Hashes::OfTheProgram)
                            }
                            GNode::Refs { cid, .. } => *cid == crate::layout::cid::RECORD,
                            _ => false,
                        }));
                    }
                    Some(Hashes::Kept(step)) => {
                        if step != 0 {
                            pending.extend(self.keys(fields, step));
                        }
                        // What the functions of the program hold.
                        pending.extend(fields.iter().filter_map(|(v, _)| match *v {
                            GValue::No(i) if self.is_closure(i) => Some(i),
                            _ => None,
                        }));
                    }
                    Some(Hashes::Entry) => {
                        if let Some(&(GValue::No(key), _)) = fields.first() {
                            pending.push(key);
                        }
                    }
                    Some(Hashes::OfTheProgram) | None => {}
                }
            }
        });
        for i in own {
            self.nodes[i].0.visit_held(&mut |k| pending.push(k));
        }
        if pending.is_empty() {
            return false;
        }
        let mut read = vec![false; self.nodes.len()];
        for (&h, &i) in &self.map {
            // That of an object that the isolates share goes along anyway.
            read[i] = heap.read_identity_hash(h).is_some() && !shared_in_the_vm(heap, h);
        }
        let mut seen = vec![false; self.nodes.len()];
        while let Some(i) = pending.pop() {
            if read[i] {
                return true;
            }
            if !std::mem::replace(&mut seen[i], true) {
                self.nodes[i].0.visit_held(&mut |k| pending.push(k));
            }
        }
        false
    }

    fn is_closure(&self, i: usize) -> bool {
        matches!(self.nodes[i].0, GNode::Instance { cid, .. } if cid == crate::layout::cid::CLOSURE)
    }

    /// The nodes of the keys of a table with these `fields`, one of which is the list of its
    /// entries, with a key at each `step` positions. A removed key is the list itself.
    fn keys<'a>(
        &'a self,
        fields: &'a [(GValue, bool)],
        step: usize,
    ) -> impl Iterator<Item = usize> + 'a {
        fields
            .iter()
            .filter_map(move |(v, _)| match *v {
                GValue::No(list) => Some((list, &self.nodes[list].0)),
                _ => None,
            })
            .flat_map(move |(list, no)| {
                let refs: &[GValue] = match no {
                    GNode::Refs { cid, refs, .. } if crate::layout::cid::is_fixed_list(*cid) => {
                        refs
                    }
                    _ => &[],
                };
                refs.iter().step_by(step).filter_map(move |key| match *key {
                    GValue::No(k) if k != list => Some(k),
                    _ => None,
                })
            })
    }

    /// What is only refused at the turn of the object.
    fn check(&mut self, heap: &Heap, h: i64) -> Result<(), IllegalMessage> {
        if self.carry == Carry::Move {
            return if is_unsendable(heap, h) {
                Err(refusal(h))
            } else {
                Ok(())
            };
        }
        let header = heap.header(h);
        if header.flags & crate::layout::flags::FORMAT == crate::layout::flags::INSTANCE
            && transferable_classes().contains(&i64::from(header.class_id))
        {
            let first = heap.object(h).and_then(|o| o.first()).map_or(0, |f| f.0);
            if first == 0 {
                // With a space more, as in the VM.
                return Err(IllegalMessage {
                    object: h,
                    text: "Illegal argument in isolate message : (TransferableTypedData has been transferred already)\n".to_string(),
                    at_exit: None,
                });
            }
            self.transferred.push(h);
        }
        Ok(())
    }
}

/// Classes whose first field is MOVED in a message (the
/// `TransferableTypedData`): the source object keeps `null`. Class
/// ids belong to the program, so the registry holds for all isolates.
fn transferable_classes() -> std::sync::RwLockReadGuard<'static, crate::hash::HashSet<i64>> {
    transferable().read().unwrap_or_else(|e| e.into_inner())
}

fn transferable() -> &'static std::sync::RwLock<crate::hash::HashSet<i64>> {
    static T: std::sync::OnceLock<std::sync::RwLock<crate::hash::HashSet<i64>>> =
        std::sync::OnceLock::new();
    T.get_or_init(Default::default)
}

thread_local! {
    /// Classes whose instances cannot go in a message, registered by the
    /// `U` lines of the RTI table ([`register_unsendable_class`]).
    static NOT_SENDABLE: RefCell<crate::hash::HashMap<i64, Unsendable>> = RefCell::new(crate::hash::HashMap::default());
    /// The classes whose instances cannot change, registered by the same lines.
    static IMMUTABLE: RefCell<crate::hash::HashSet<i64>> = RefCell::new(crate::hash::HashSet::default());
    /// What leaves the isolate group, and the name of what does not, by the same lines.
    static OUTSIDE: RefCell<crate::hash::HashMap<i64, Outside>> = RefCell::new(crate::hash::HashMap::default());
    /// The classes that write into the string of their first field, a `StringBuffer`, by the
    /// same lines. Any other string is a value, which a message to the same isolate shares.
    static WRITES_ITS_TEXT: RefCell<crate::hash::HashSet<i64>> = RefCell::new(crate::hash::HashSet::default());
    /// The classes of the hash tables that ask a hash code to the program, and the classes
    /// with one, by the same lines.
    static HASHES: RefCell<crate::hash::HashMap<i64, Hashes>> = RefCell::new(crate::hash::HashMap::default());
    /// The class of the `Expando`s, registered by the same lines.
    static EXPANDOS: RefCell<crate::hash::HashSet<i64>> = RefCell::new(crate::hash::HashSet::default());
    /// The description of the last refused message.
    static LAST_REJECTION: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Why the instances of a class cannot go in a message.
struct Unsendable {
    /// The description the refusal carries (the VM text).
    text: String,
    /// What `Isolate.exit` says of the object.
    at_exit: String,
    /// The refusal only holds while the first field is not `null`.
    while_active: bool,
}

/// What a message that leaves the isolate group does with a class: see
/// [`refused_outside_the_group`]. Any other class is refused as a regular instance.
#[derive(Clone)]
enum Outside {
    /// Its instances go.
    Goes,
    /// Its instances do not, but a type of the class does.
    TypeGoes,
    /// Its instances are refused by this name.
    Kind(String),
}

/// What a class has to do with the hash codes of the keys of a table.
#[derive(Clone, Copy, PartialEq)]
enum Hashes {
    /// A `_Map` or a `_Set`, with a key at each so many positions of its data: where a message
    /// arrives, its index is made again with the hash codes of the keys.
    IndexedAgain(usize),
    /// A table with functions of the program, whose copy keeps the index; 0 when its keys are
    /// in entries.
    Kept(usize),
    /// An entry of a `HashMap` or a `HashSet`, which keeps the hash code of its first field.
    Entry,
    /// The `hashCode` of its instances is of the program.
    OfTheProgram,
}

/// Registers a class that no message carries or whose instances a message treats in another
/// way, from its line of the RTI table (`emit_native/src/lower/unsendable.rs`). The
/// description is the VM's without the private library suffix.
fn register_unsendable_class(class: i64, line: &str) {
    let (kind, rest) = line.split_once(' ').unwrap_or((line, ""));
    let outside = match kind {
        "X" => Some(Outside::Goes),
        "T" => Some(Outside::TypeGoes),
        "I" | "N" if !rest.is_empty() => Some(Outside::Kind(rest.to_string())),
        // The bodies of `sync*` are instances of two classes of the library in the VM.
        "K" if rest != "SuspendState" => Some(Outside::Kind(rest.to_string())),
        _ => None,
    };
    if let Some(outside) = outside {
        OUTSIDE.with(|o| o.borrow_mut().insert(class, outside));
    }
    let hashes = match kind {
        "X" => rest.parse().ok().map(Hashes::IndexedAgain),
        "H" => rest.parse().ok().map(Hashes::Kept),
        "Y" => Some(Hashes::Entry),
        "Q" => Some(Hashes::OfTheProgram),
        _ => None,
    };
    if let Some(hashes) = hashes {
        HASHES.with(|t| t.borrow_mut().insert(class, hashes));
    }
    if kind == "I" {
        IMMUTABLE.with(|i| i.borrow_mut().insert(class));
    }
    if matches!(kind, "I" | "N" | "X" | "T" | "H" | "Y" | "Q") {
        return;
    }
    if kind == "B" {
        WRITES_ITS_TEXT.with(|w| w.borrow_mut().insert(class));
        return;
    }
    if kind == "E" {
        EXPANDOS.with(|e| e.borrow_mut().insert(class));
        return;
    }
    let (text, at_exit) = match rest.split_once(' ') {
        Some((uri, name)) if kind == "M" => (
            format!(
                "object is unsendable - Library:'{uri}' Class: {name} (see restrictions listed at `SendPort.send()` documentation for more information)\n"
            ),
            // Without a space, as in the VM (`runtime/lib/isolate.cc`).
            "is unsendable object (see restrictions listed at`SendPort.send()` documentation for more information)".to_string(),
        ),
        _ => (format!("(object is a {rest})\n"), format!("is a {rest}")),
    };
    NOT_SENDABLE.with(|n| {
        n.borrow_mut().insert(
            class,
            Unsendable {
                text,
                at_exit,
                while_active: kind == "S",
            },
        )
    });
}

/// Copies exact UTF-16 units from adaptive native accumulator storage.
fn accumulator_units(heap: &Heap, h: i64) -> Vec<u16> {
    let p = heap.attachment(h) as *const TextAccumulator;
    if p.is_null() {
        return Vec::new();
    }
    // SAFETY: the live accumulator owns TextAccumulator storage; no mutation
    // or collection occurs while this heap borrow copies its units.
    #[allow(unsafe_code)]
    unsafe {
        (*p).text().units().collect()
    }
}

/// The elements of a `_List`/`_ImmutableList` as a graph node, by shape.
fn fixed_list_node(heap: &Heap, h: i64, class: i32, v: &mut dyn FnMut(i64) -> GValue) -> GNode {
    use crate::lists::{Element, RefElements};
    match heap.list_elements(h) {
        RefElements::General(e) => GNode::Refs {
            cid: class,
            word0: e.len() as i64,
            refs: e.iter().map(|&x| v(x)).collect(),
        },
        RefElements::Int(e) => GNode::Compact {
            cid: class,
            shape: Element::Int,
            elements: e.to_vec(),
        },
        RefElements::Double(e) => GNode::Compact {
            cid: class,
            shape: Element::Double,
            elements: e.iter().map(|d| d.to_bits() as i64).collect(),
        },
        RefElements::Bool(e) => GNode::Compact {
            cid: class,
            shape: Element::Bool,
            elements: e.to_vec(),
        },
    }
}

/// The node of block `h` (already checked: neither immediate, nor static, nor a program
/// attachment). `v` translates each reference found.
fn block_node(heap: &Heap, h: i64, v: &mut dyn FnMut(i64) -> GValue) -> GNode {
    use crate::layout::{cid, flags};
    let c = *heap.header(h);
    let class = c.class_id;
    let shape = c.flags & flags::FORMAT;
    if shape == flags::INSTANCE {
        if cid::is_typed(class) {
            // View (`INSTANCE`, cids 36–65): the base and the offset.
            let t = heap.typed(h).expect("live view");
            return GNode::View {
                cid: class,
                base: v(t.base.unwrap_or(0)),
                offset: t.offset,
                len: t.len,
            };
        }
        let object = heap.object(h).expect("live object");
        let fields = (object.to_vec().iter())
            .map(|&(bits, is_ref_kind)| {
                (
                    if is_ref_kind {
                        v(bits)
                    } else {
                        GValue::Word(bits)
                    },
                    is_ref_kind,
                )
            })
            .collect();
        return GNode::Instance { cid: class, fields };
    }
    if shape == flags::REFS {
        if cid::is_fixed_list(class) {
            return fixed_list_node(heap, h, class, v);
        }
        if class == cid::RECORD {
            let fields = heap.record(h).expect("live record");
            return GNode::Refs {
                cid: class,
                word0: fields.len() as i64,
                refs: fields.iter().map(|&x| v(x)).collect(),
            };
        }
        // Another `REFS`: word 0 is the number of references.
        let p = heap.words(h);
        let n = usize::try_from(p[0])
            .unwrap_or(0)
            .min(p.len().saturating_sub(1));
        return GNode::Refs {
            cid: class,
            word0: p[0],
            refs: p[1..=n].iter().map(|&x| v(x)).collect(),
        };
    }
    // `RAW`.
    if c.flags & flags::ATTACHMENT != 0 {
        if class == cid::REGEXP_PROGRAM {
            let (source, options, recompile) = re_program_pattern(heap, h);
            return GNode::ReProgram {
                source,
                options,
                recompile,
            };
        }
        return GNode::Accumulator(accumulator_units(heap, h));
    }
    if cid::is_string(class) {
        let text = heap.text(h).expect("string viva").to_string_fn();
        return if heap.is_permanent(h) {
            GNode::Literal(text)
        } else {
            GNode::Text(text)
        };
    }
    if cid::is_typed(class) {
        let t = heap.typed(h).expect("live typed list");
        let bytes = heap.typed_bytes(h).map(<[u8]>::to_vec).unwrap_or_default();
        return GNode::Typed { ty: t.ty, bytes };
    }
    if cid::is_fixed_list(class) {
        // Compact: `list_elements` tells the shape.
        return fixed_list_node(heap, h, class, v);
    }
    GNode::RawHandle {
        cid: class,
        flags: c.flags,
        words: heap.words(h).into(),
    }
}

/// Whether a type of `class` leaves the isolate group.
pub(crate) fn type_leaves_the_group(class: i64) -> bool {
    OUTSIDE.with(|o| matches!(o.borrow().get(&class), Some(Outside::TypeGoes)))
}

/// Throws the error of a message from `root` that leaves the isolate group and reaches what
/// does not, as `MessageSerializer::Trace` (`runtime/vm/message_snapshot.cc`), in its order.
fn refused_outside_the_group(root: i64) -> bool {
    use crate::layout::cid;
    enum Step {
        Object(i64),
        /// The type of a list, a map or a set, whose arguments go with it.
        Arguments(i64),
    }
    let found = HEAP.with(|heap| {
        let heap = heap.borrow();
        let mut seen = crate::hash::HashSet::default();
        let mut pending = vec![Step::Object(root)];
        while let Some(step) = pending.pop() {
            let h = match step {
                Step::Object(h) => h,
                Step::Arguments(t) => match type_kept_in_the_group(t, true) {
                    Some((t, text)) => return Some((Step::Arguments(t), text.to_string())),
                    None => continue,
                },
            };
            if !crate::layout::is_object(h) || heap.is_static(h) || !seen.insert(h) {
                continue;
            }
            let header = heap.header(h);
            let class = i64::from(header.class_id);
            let first = || heap.object(h).and_then(|o| o.first()).map_or(0, |f| f.0);
            let regular = || Some("is a regular instance reachable via ".to_string());
            let text = if class == i64::from(cid::CLOSURE) {
                Some("is a Closure reachable via ".to_string())
            } else if class == i64::from(cid::RECORD)
                || class >= i64::from(crate::layout::SHAPE_BASE_ID)
            {
                Some("is a Record reachable via ".to_string())
            } else if class == TYPE_CLASS {
                type_kept_in_the_group(first(), false).map(|(_, text)| text.to_string())
            } else if transferable_classes().contains(&class) {
                (first() == 0)
                    .then(|| "TransferableTypedData has been transferred already".to_string())
            } else if class < crate::layout::FIRST_FREE_CID {
                None
            } else {
                OUTSIDE.with(|o| match o.borrow().get(&class) {
                    Some(Outside::Goes) => None,
                    Some(Outside::Kind(kind)) => Some(format!("is a {kind} reachable via ")),
                    Some(Outside::TypeGoes) | None => regular(),
                })
            };
            if let Some(text) = text {
                return Some((Step::Object(h), text));
            }
            let ty = crate::layout::type_word(header.metadata);
            if ty != 0 {
                pending.push(Step::Arguments(i64::from(ty) - 1));
            }
            heap.visit_body_references(h, &mut |x| pending.push(Step::Object(x)));
        }
        None
    });
    let Some((refused, mut text)) = found else {
        return false;
    };
    let object = match refused {
        Step::Object(h) => {
            if text.ends_with("via ") {
                text.push_str(&way_to_refused(root, h, true));
            }
            h
        }
        // The VM has a line for the type arguments, with their hash.
        Step::Arguments(t) => dartforge_rti_object_type(t),
    };
    throw_argument_error_value(object, &text);
    true
}

impl Reached {
    /// The copies that go to another isolate get the marks and the numbers of the objects that
    /// the isolates of the VM share, by which a copy of a copy is still the same object. An
    /// isolate that ends gives no new one: nobody has what it did not send.
    fn share(&mut self, heap: &mut Heap) -> Vec<(usize, u64)> {
        use crate::layout::cid;
        let moved = self.carry == Carry::Move;
        let mut shared = Vec::new();
        let mut last = (0, false);
        for (&h, &i) in &self.map {
            let (no, meta) = &mut self.nodes[i];
            let class = match no {
                GNode::Text(_) => {
                    *meta = if moved {
                        heap.text_mark(h)
                    } else {
                        heap.share_text(h)
                    };
                    continue;
                }
                GNode::Instance { cid, .. } | GNode::RawHandle { cid, .. } => *cid,
                _ => continue,
            };
            if last.0 != class {
                let immutable = IMMUTABLE.with(|c| c.borrow().contains(&i64::from(class)));
                last = (class, immutable || cid::is_simd(class));
            }
            // A canonical one has its own way (`Graph::instantiations`).
            let one = last.1
                || class == cid::CLOSURE
                    && shared_in_the_vm(heap, h)
                    && canonical_tearoff(heap, h).is_none();
            if !one {
                continue;
            }
            if moved {
                shared.extend(heap.shared_id(h).map(|id| (i, id)));
            } else {
                shared.push((i, heap.share_object(h)));
            }
        }
        shared
    }
}

/// [`graph_of`]; the refusal tells the way to the object ([`way_to`]), which is only looked
/// for then.
fn copy_to_graph(root: i64, carry: Carry) -> Result<Graph, IllegalMessage> {
    graph_of(root, carry).map_err(|mut refused| {
        let way = way_to_refused(root, refused.object, false);
        refused.text.push_str(&way);
        if let Some(text) = &mut refused.at_exit {
            text.insert_str(0, &way);
        }
        refused
    })
}

/// Copies the value `root` (a value in a `Ref` position) into a graph.
///
/// The objects go level by level, as in the VM (`object_graph_copy.cc`): a program sees
/// the order in the object that a refusal names and in the `hashCode` calls of
/// [`redo_copied_indices`], which follows the nodes. What a closure holds has a level of its own
/// ([`Held`]).
fn graph_of(root: i64, carry: Carry) -> Result<Graph, IllegalMessage> {
    let mut reached = Reached {
        carry,
        map: crate::hash::HashMap::default(),
        found: Vec::new(),
        later: std::collections::VecDeque::new(),
        refused: None,
        nodes: Vec::new(),
        shared: crate::hash::HashMap::default(),
        types: (carry != Carry::Share).then(MessageTypes::default),
        lates: Vec::new(),
        instantiations: Vec::new(),
        weak: Vec::new(),
        classes: std::collections::BTreeSet::new(),
        transferred: Vec::new(),
        references: Vec::new(),
        waiting: Vec::new(),
    };
    let moved = carry == Carry::Move;
    if moved {
        // A weak object must not bring back what already died.
        HEAP.with(|heap| heap.borrow_mut().arc_settle());
    }
    let r = HEAP.with(|heap| reached.value(&heap.borrow(), root));
    if let Some(h) = reached.refused {
        return Err(refusal(h));
    }
    let mut i = 0;
    loop {
        HEAP.with(|heap| reached.walk(&heap.borrow(), i))?;
        i = reached.found.len();
        // Nothing else waits: each entry whose key was found goes, in the order of the VM, and
        // its value can reach other keys.
        HEAP.with(|heap| {
            let heap = heap.borrow();
            let mut at = 0;
            while let Some(&(holder, key, value)) = reached.waiting.get(at) {
                let Some(&k) = reached.map.get(&key) else {
                    at += 1;
                    continue;
                };
                let value = reached.value(&heap, value);
                reached
                    .weak
                    .push(WeakEdge::Entry(holder, GValue::No(k), value));
                reached.waiting.swap_remove(at);
            }
        });
        if i == reached.found.len() {
            break;
        }
    }
    // The value of an entry, when nothing came after it.
    if let Some(h) = reached.refused {
        return Err(refusal(h));
    }
    let shared = if matches!(carry, Carry::Copy | Carry::Move) {
        HEAP.with(|heap| reached.share(&mut heap.borrow_mut()))
    } else {
        Vec::new()
    };
    let hashes: Vec<(GValue, u32)> = HEAP.with(|heap| {
        let heap = heap.borrow();
        if moved {
            let nodes = reached.map.iter().map(|(&h, &i)| (h, GValue::No(i)));
            let all = nodes.chain(reached.shared.iter().map(|(&h, &value)| (h, value)));
            return all
                .filter_map(|(h, value)| Some((value, heap.read_identity_hash(h)?)))
                .collect();
        }
        // What the VM shares has one hash, here and there.
        let all = reached.a_key_reads_identity_hashes(&heap);
        let one = |h| match carry {
            Carry::Control => i64::from(heap.class(h)) == TYPE_CLASS,
            _ => shared_in_the_vm(&heap, h),
        };
        let shared = reached.map.iter().filter_map(|(&h, &i)| {
            let hash = heap.read_identity_hash(h)?;
            (all || one(h)).then_some((GValue::No(i), hash))
        });
        let hashes = shared.collect();
        for &(i, target) in &reached.references {
            if let Some(&t) = reached.map.get(&target)
                && !shared_in_the_vm(&heap, target)
            {
                reached.weak.push(WeakEdge::Target(i, GValue::No(t)));
            }
        }
        hashes
    });
    // Sent `TransferableTypedData` become empty at the source.
    if !reached.transferred.is_empty() {
        HEAP.with(|heap| {
            let mut heap = heap.borrow_mut();
            for h in std::mem::take(&mut reached.transferred) {
                if heap.object(h).is_some_and(|o| !o.is_empty()) {
                    heap.set_field(h, 0, 0, true);
                }
            }
        });
    }
    let tables = METHODS.with(|m| {
        let m = m.borrow();
        (reached.classes.iter())
            .filter_map(|&c| m.get(&c).map(|t| (c, t.clone())))
            .collect()
    });
    Ok(Graph {
        origin: isolate_id(),
        types: reached.types,
        tables,
        lates: reached.lates,
        instantiations: reached.instantiations,
        shared,
        weak: reached.weak,
        hashes,
        moved,
        epoch: HEAP.with(|heap| heap.borrow().layout_epoch),
        ..Graph::bare(reached.nodes, r)
    })
}

impl Graph {
    /// Calls `f` for the root and for each edge of the graph.
    fn visit_values(&self, mut f: impl FnMut(&GValue)) {
        f(&self.root);
        for (no, _) in &self.nodes {
            match no {
                GNode::Instance { fields, .. } => fields.iter().for_each(|(v, _)| f(v)),
                GNode::Refs { refs, .. } => refs.iter().for_each(&mut f),
                GNode::View { base, .. } => f(base),
                GNode::Compact { .. }
                | GNode::RawHandle { .. }
                | GNode::Text(_)
                | GNode::Literal(_)
                | GNode::Accumulator(_)
                | GNode::ReProgram { .. }
                | GNode::Typed { .. }
                | GNode::FromRuntime { .. } => {}
            }
        }
        for edge in &self.weak {
            match edge {
                WeakEdge::Target(_, target) => f(target),
                WeakEdge::Entry(_, key, value) => {
                    f(key);
                    f(value);
                }
            }
        }
    }

    /// The graph of these nodes, without anything that the heap keeps outside the objects.
    fn bare(nodes: Vec<(GNode, i64)>, root: GValue) -> Graph {
        Graph {
            nodes,
            root,
            origin: 0,
            types: None,
            tables: Vec::new(),
            lates: Vec::new(),
            instantiations: Vec::new(),
            shared: Vec::new(),
            weak: Vec::new(),
            hashes: Vec::new(),
            moved: false,
            epoch: crate::heap::LAYOUT_EPOCH.load(std::sync::atomic::Ordering::Acquire),
        }
    }

    /// This graph with the object layouts of the epoch `to`: a reload changed them while the
    /// message waited. As [`crate::heap::Heap::migrate_instances`] does to the objects.
    #[cold]
    fn with_layouts_of(&self, to: u64) -> Graph {
        let mut graph = self.clone();
        for change in layout_changes_between(self.epoch, to) {
            let origin = |no: &GNode| match no {
                GNode::Instance { cid, .. } => change.get(&i64::from(*cid)),
                _ => None,
            };
            graph.lates = (graph.lates.iter())
                .filter_map(|&(i, field)| match origin(&graph.nodes[i].0) {
                    // A negative index is not of a field.
                    Some(origin) if field >= 0 => {
                        let to = origin.iter().position(|&from| from == field)?;
                        Some((i, to as i64))
                    }
                    _ => Some((i, field)),
                })
                .collect();
            for (no, _) in &mut graph.nodes {
                let Some(origin) = origin(no) else { continue };
                if let GNode::Instance { fields, .. } = no {
                    let old = std::mem::take(fields);
                    let field = |&from: &i64| usize::try_from(from).ok().and_then(|i| old.get(i));
                    *fields = (origin.iter())
                        .map(|from| field(from).copied().unwrap_or((GValue::Word(0), false)))
                        .collect();
                }
            }
        }
        graph.epoch = to;
        graph
    }

    /// A single-value graph, without nodes (runtime answers): `null` or
    /// a `Smi`.
    fn immediate(r: i64) -> Graph {
        Graph::bare(Vec::new(), GValue::Word(r))
    }

    /// The graph of `null`.
    pub fn null_val() -> Graph {
        Graph::immediate(0)
    }

    /// The graph of the `int` `v`.
    pub fn from_int(v: i64) -> Graph {
        Portable::Int(v).to_graph()
    }

    fn node(&self, v: &GValue) -> Option<&GNode> {
        match *v {
            GValue::No(i) => self.nodes.get(i).map(|(node, _)| node),
            _ => None,
        }
    }

    /// The elements of a control message (`[0, type, …]`), read where they are: whoever
    /// serves it may be at the entry of a function, where nothing may allocate in the
    /// heap or run Dart code. A list of numbers alone asks for nothing: a port or a
    /// capability is an object.
    fn control_items(&self) -> &[GValue] {
        use crate::layout::cid;
        let (length, storage) = match self.node(&self.root) {
            // The length (field 0, raw) and the storage (field 1).
            Some(GNode::Instance {
                cid: cid::GROWABLE_LIST,
                fields,
            }) => match fields.get(..2) {
                Some([(GValue::Word(n), false), (storage, _)]) => {
                    (usize::try_from(*n).unwrap_or(0), self.node(storage))
                }
                _ => return &[],
            },
            list => (usize::MAX, list),
        };
        match storage {
            Some(GNode::Refs { cid: c, refs, .. }) if cid::is_fixed_list(*c) => {
                &refs[..length.min(refs.len())]
            }
            _ => &[],
        }
    }

    /// The `int` that the reference `v` is.
    fn int_at(&self, v: &GValue) -> Option<i64> {
        match *v {
            GValue::Word(w) => (w != 0 && smi::is_smi(w)).then(|| smi::value(w)),
            _ => match self.node(v)? {
                GNode::RawHandle {
                    cid: crate::layout::cid::MINT,
                    words,
                    ..
                } => words.first().copied(),
                _ => None,
            },
        }
    }

    /// The `_id` of the `_SendPort` or `_Capability` that `v` is, as [`object_id`].
    fn id_at(&self, v: &GValue) -> Option<i64> {
        match self.node(v)? {
            GNode::FromRuntime { id, .. } => Some(*id),
            GNode::Instance { fields, .. } => match fields.first()? {
                (GValue::Word(bits), false) => Some(*bits),
                (v, true) => self.int_at(v),
                _ => None,
            },
            _ => None,
        }
    }

    /// Whether `v` is `true`.
    fn is_true_at(&self, v: &GValue) -> bool {
        matches!(*v, GValue::Static(h) if portable_from_static(h).bool() == Some(true))
    }

    /// The message whose value is `v`, of this graph, without the nodes that `v` does not
    /// reach: the destination creates every node of a message.
    fn part(mut self, v: GValue) -> Graph {
        let mut place = vec![None; self.nodes.len()];
        let mut stack = vec![v];
        loop {
            while let Some(v) = stack.pop() {
                if let GValue::No(i) = v
                    && place[i].is_none()
                {
                    place[i] = Some(0);
                    stack.extend(self.nodes[i].0.values_mut().into_iter().map(|v| *v));
                }
            }
            // An entry whose key stays takes its value along, which can reach other keys.
            stack.extend(self.weak.iter().filter_map(|edge| match *edge {
                WeakEdge::Entry(holder, key, value @ GValue::No(i)) => {
                    let key_stays = !matches!(key, GValue::No(k) if place[k].is_none());
                    (key_stays && place[holder].is_some() && place[i].is_none()).then_some(value)
                }
                _ => None,
            }));
            if stack.is_empty() {
                break;
            }
        }
        // The nodes that stay keep their order.
        for (new, old) in place.iter_mut().flatten().enumerate() {
            *old = new;
        }
        let moved = |v: &mut GValue| {
            if let GValue::No(i) = v
                && let Some(new) = place[*i]
            {
                *i = new;
            }
        };
        let stays = |v: &GValue| !matches!(v, GValue::No(i) if place[*i].is_none());
        // What a weak object holds goes only if something else reaches it, as in a copy.
        self.weak.retain_mut(|edge| {
            let (holder, values) = match edge {
                WeakEdge::Target(holder, target) => (holder, vec![target]),
                WeakEdge::Entry(holder, key, value) => (holder, vec![key, value]),
            };
            let Some(new) = place[*holder] else {
                return false;
            };
            if !values.iter().all(|v| stays(v)) {
                return false;
            }
            *holder = new;
            values.into_iter().for_each(&moved);
            true
        });
        self.shared.retain_mut(|(i, _)| match place[*i] {
            Some(new) => {
                *i = new;
                true
            }
            None => false,
        });
        self.instantiations.retain_mut(|(i, _)| match place[*i] {
            Some(new) => {
                *i = new;
                true
            }
            None => false,
        });
        self.hashes.retain_mut(|(v, _)| {
            let stays = stays(v);
            moved(v);
            stays
        });
        let mut kept = place.iter().map(Option::is_some);
        self.nodes.retain(|_| kept.next() == Some(true));
        for (node, _) in &mut self.nodes {
            node.values_mut().into_iter().for_each(&moved);
        }
        self.root = v;
        moved(&mut self.root);
        self.lates = (self.lates.iter())
            .filter_map(|&(i, field)| Some((place[i]?, field)))
            .collect();
        // The nodes have the indices of their types, and not all of them say their class.
        if self.nodes.is_empty() {
            self.types = None;
            self.tables.clear();
        }
        self
    }
}

/// A value the runtime reads or builds outside a heap (the messages of the
/// native services — the VM's `Dart_CObject`): `null`, `bool`, `int`,
/// `double`, `String`, list, `Uint8List` and, only when reading, the fields of an
/// object (the reply `SendPort`).
#[derive(Clone, Debug)]
pub enum Portable {
    Null,
    Bool(bool),
    Int(i64),
    Double(f64),
    Str(String),
    List(Vec<Portable>),
    /// The bytes of a typed list (of any element type, like the VM's
    /// `CObjectTypedData`).
    Bytes(Vec<u8>),
    /// A typed list of `ty` elements (the runtime's `TIPO_*`).
    Typed(u8, Vec<u8>),
    /// A runtime object with one integer field (see [`GNode::FromRuntime`]).
    FromRuntime {
        cid: i32,
        id: i64,
    },
    Object(Vec<Portable>),
}

impl Portable {
    pub fn int(&self) -> Option<i64> {
        match self {
            Portable::Int(x) => Some(*x),
            _ => None,
        }
    }
    pub fn bool(&self) -> Option<bool> {
        match self {
            Portable::Bool(b) => Some(*b),
            _ => None,
        }
    }
    pub fn str(&self) -> Option<&str> {
        match self {
            Portable::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn bytes(&self) -> Option<&[u8]> {
        match self {
            Portable::Bytes(b) => Some(b),
            _ => None,
        }
    }
    pub fn list(&self) -> Option<&[Portable]> {
        match self {
            Portable::List(l) => Some(l),
            _ => None,
        }
    }
}

/// A static object of the image (`GValue::Static`) read without a heap: the `bool`
/// boxes and the string literals (the block is constant and lives for the whole
/// process; `layout` gives the offsets).
fn portable_from_static(h: i64) -> Portable {
    use crate::layout::{HANDLE_OFFSET, cid, offsets};
    let b = (h - HANDLE_OFFSET) as *const u8;
    // SAFETY: `h` is the handle of a static object (checked when copying), a
    // constant block of the image section with the whole header and body.
    #[allow(unsafe_code)]
    unsafe {
        let c = *(b as *const crate::layout::Header);
        let word = |d: usize| *(b.add(d) as *const i64);
        match c.class_id {
            cid::BOOL => Portable::Bool(word(offsets::VALUE) != 0),
            cid::ONE_BYTE_STRING => {
                let n = word(offsets::LENGTH) as usize;
                let u = std::slice::from_raw_parts(b.add(offsets::UNITS), n);
                Portable::Str(u.iter().map(|&x| char::from(x)).collect())
            }
            cid::TWO_BYTE_STRING => {
                let n = word(offsets::LENGTH) as usize;
                let u = std::slice::from_raw_parts(b.add(offsets::UNITS) as *const u16, n);
                Portable::Str(String::from_utf16_lossy(u))
            }
            _ => Portable::Null,
        }
    }
}

impl Graph {
    /// The graph read as [`Portable`] (on a thread without a Dart heap). A cycle,
    /// which service messages never have, becomes `Null` on the way back.
    pub fn to_portable(&self) -> Portable {
        /// The word `v`; `is_ref_kind` says whether it is in a `Ref` position (otherwise,
        /// the bits of a scalar field, read as `int`).
        fn val(g: &Graph, v: &GValue, is_ref_kind: bool, visiting: &mut Vec<bool>) -> Portable {
            match *v {
                GValue::Word(bits) if !is_ref_kind => Portable::Int(bits),
                GValue::Word(0) => Portable::Null,
                GValue::Word(bits) if smi::is_smi(bits) => Portable::Int(smi::value(bits)),
                GValue::Word(_) => Portable::Null,
                GValue::Static(h) => portable_from_static(h),
                GValue::Same(_) | GValue::Constant(_) | GValue::TearOff { .. } => Portable::Null,
                GValue::No(i) => {
                    if visiting[i] {
                        return Portable::Null;
                    }
                    visiting[i] = true;
                    let r = no(g, &g.nodes[i].0, visiting);
                    visiting[i] = false;
                    r
                }
            }
        }
        fn no(g: &Graph, n: &GNode, visiting: &mut Vec<bool>) -> Portable {
            use crate::layout::cid;
            use crate::lists::Element;
            match n {
                GNode::Text(t) | GNode::Literal(t) => Portable::Str(t.to_dart_string()),
                GNode::RawHandle {
                    cid: cid::MINT,
                    words,
                    ..
                } => Portable::Int(words.first().copied().unwrap_or(0)),
                GNode::RawHandle {
                    cid: cid::DOUBLE,
                    words,
                    ..
                } => Portable::Double(f64::from_bits(words.first().copied().unwrap_or(0) as u64)),
                GNode::Refs { cid: c, refs, .. } if cid::is_fixed_list(*c) => {
                    Portable::List(refs.iter().map(|x| val(g, x, true, visiting)).collect())
                }
                GNode::Compact {
                    shape, elements, ..
                } => Portable::List(
                    elements
                        .iter()
                        .map(|&x| match shape {
                            Element::Double => Portable::Double(f64::from_bits(x as u64)),
                            Element::Bool => Portable::Bool(x != 0),
                            _ => Portable::Int(x),
                        })
                        .collect(),
                ),
                GNode::Instance {
                    cid: cid::GROWABLE_LIST,
                    fields,
                } => {
                    // The length (field 0, raw) and the storage (field 1).
                    let n = match fields.first() {
                        Some((GValue::Word(n), false)) => usize::try_from(*n).unwrap_or(0),
                        _ => 0,
                    };
                    match fields.get(1).map(|(d, _)| val(g, d, true, visiting)) {
                        Some(Portable::List(mut items)) => {
                            items.truncate(n);
                            Portable::List(items)
                        }
                        _ => Portable::List(Vec::new()),
                    }
                }
                GNode::Instance { fields, .. } => Portable::Object(
                    fields
                        .iter()
                        .map(|(x, is_ref_kind)| val(g, x, *is_ref_kind, visiting))
                        .collect(),
                ),
                GNode::Typed { bytes, .. } => Portable::Bytes(bytes.clone()),
                GNode::FromRuntime { cid, id } => Portable::FromRuntime { cid: *cid, id: *id },
                GNode::View {
                    cid: c,
                    base,
                    offset,
                    len,
                } => {
                    let ty = if *c >= cid::BYTE_DATA_VIEW {
                        TYPE_UINT8
                    } else {
                        ((*c - cid::FIRST_VIEW) % cid::ELEMENT_TYPES) as u8
                    };
                    let n = len * element_size(ty);
                    match val(g, base, true, visiting) {
                        Portable::Bytes(b) => Portable::Bytes(
                            b[(*offset).min(b.len())..(offset + n).min(b.len())].to_vec(),
                        ),
                        _ => Portable::Null,
                    }
                }
                _ => Portable::Null,
            }
        }
        let mut visiting = vec![false; self.nodes.len()];
        val(self, &self.root, true, &mut visiting)
    }
}

impl Portable {
    /// The graph of this value.
    pub fn to_graph(&self) -> Graph {
        fn no(n: GNode, nodes: &mut Vec<(GNode, i64)>) -> GValue {
            nodes.push((n, 0));
            GValue::No(nodes.len() - 1)
        }
        fn val(p: &Portable, nodes: &mut Vec<(GNode, i64)>) -> GValue {
            use crate::layout::{cid, flags};
            match p {
                Portable::Null | Portable::Object(_) => GValue::Word(0),
                Portable::Bool(b) => GValue::Static(Heap::box_bool(*b)),
                Portable::Int(x) => match smi::of(*x) {
                    Some(r) => GValue::Word(r),
                    None => no(
                        GNode::RawHandle {
                            cid: cid::MINT,
                            flags: flags::RAW,
                            words: Box::new([*x]),
                        },
                        nodes,
                    ),
                },
                Portable::Double(x) => no(
                    GNode::RawHandle {
                        cid: cid::DOUBLE,
                        flags: flags::RAW,
                        words: Box::new([x.to_bits() as i64]),
                    },
                    nodes,
                ),
                Portable::Str(s) => no(GNode::Text(Text::from_rust_str(s)), nodes),
                Portable::List(items) => {
                    let i = nodes.len();
                    nodes.push((GNode::Accumulator(Vec::new()), 0));
                    let refs: Vec<GValue> = items.iter().map(|x| val(x, nodes)).collect();
                    nodes[i] = (
                        GNode::Refs {
                            cid: cid::LIST,
                            word0: refs.len() as i64,
                            refs,
                        },
                        0,
                    );
                    GValue::No(i)
                }
                Portable::Bytes(b) => no(
                    GNode::Typed {
                        ty: TYPE_UINT8,
                        bytes: b.clone(),
                    },
                    nodes,
                ),
                Portable::Typed(ty, b) => no(
                    GNode::Typed {
                        ty: *ty,
                        bytes: b.clone(),
                    },
                    nodes,
                ),
                Portable::FromRuntime { cid, id } => {
                    no(GNode::FromRuntime { cid: *cid, id: *id }, nodes)
                }
            }
        }
        let mut nodes = Vec::new();
        let root = val(self, &mut nodes);
        Graph::bare(nodes, root)
    }
}

/// Allocates, in this isolate's heap, the empty block of node `no` (the references
/// are left for later: the graph may have cycles). `None` for the view, which
/// needs the base already allocated, and for attachments (accumulator, `RegExp`
/// program), which the runtime creates outside the heap borrow
/// ([`allocate_attachment`]).
fn allocate_node(heap: &mut Heap, no: &GNode) -> Option<i64> {
    use crate::layout::{cid, flags};
    Some(match no {
        GNode::Instance { cid: c, fields } => {
            let empties: Vec<crate::heap::Field> = fields
                .iter()
                .map(|&(_, is_ref_kind)| (0, is_ref_kind))
                .collect();
            heap.new_object(i64::from(*c), &empties)
        }
        GNode::Refs {
            cid: c,
            word0,
            refs,
        } => {
            if cid::is_fixed_list(*c) {
                heap.new_list(*c, refs.len(), crate::lists::Element::General)
            } else if *c == cid::RECORD {
                heap.new_record(&vec![0; refs.len()])
            } else {
                let h = heap.allocate(*c, 1 + refs.len(), flags::REFS);
                heap.words_mut(h)[0] = *word0;
                h
            }
        }
        GNode::Compact {
            cid: c,
            shape,
            elements,
        } => {
            let h = heap.new_list(*c, elements.len(), *shape);
            // Before publishing: no barrier (and they are scalars).
            heap.words_mut(h)[1..=elements.len()].copy_from_slice(elements);
            h
        }
        GNode::RawHandle {
            cid: c,
            flags: f,
            words,
        } => {
            let h = heap.allocate(*c, words.len(), *f);
            heap.words_mut(h).copy_from_slice(words);
            h
        }
        GNode::Text(t) => heap.allocate_string(t.view()),
        GNode::Literal(t) => heap.string_literal(t.view()),
        GNode::Typed { ty, bytes } => {
            let ty = if *ty == TYPE_BYTE_DATA {
                TYPE_UINT8
            } else {
                *ty
            };
            let h = heap.new_typed(ty, bytes.len() / element_size(ty));
            if let Some(b) = heap.typed_bytes_mut(h) {
                let n = b.len().min(bytes.len());
                b[..n].copy_from_slice(&bytes[..n]);
            }
            h
        }
        GNode::FromRuntime { cid, id } => heap.new_object(i64::from(*cid), &[(*id, false)]),
        GNode::View { .. } | GNode::Accumulator(_) | GNode::ReProgram { .. } => return None,
    })
}

/// The block of a node with a native attachment (the `StringBuffer` accumulator, the
/// `RegExp` program), created by the attachment owner (`natives_strings.rs`,
/// `regexp.rs`), which borrows the heap itself. `None` for the other nodes.
fn allocate_attachment(no: &GNode) -> Option<i64> {
    match no {
        GNode::Accumulator(u) => Some(new_accumulator_with(u.clone())),
        GNode::ReProgram {
            source,
            options,
            recompile,
        } => Some(recompile(source, *options)),
        _ => None,
    }
}

/// Recreates the graph in this isolate's heap and returns the value (in a
/// `Ref` position). All nodes are allocated first, rooted, and the edges
/// linked afterwards — the graph may have cycles.
fn materialize(g: &Graph) -> i64 {
    let epoch = HEAP.with(|heap| heap.borrow().layout_epoch);
    let current;
    let g = if g.epoch < epoch {
        current = g.with_layouts_of(epoch);
        &current
    } else {
        g
    };
    let same = g.origin == isolate_id();
    // The method tables of the classes this isolate has not seen yet.
    if !g.tables.is_empty() {
        METHODS.with(|m| {
            let mut m = m.borrow_mut();
            for (c, t) in &g.tables {
                m.entry(*c).or_insert_with(|| t.clone());
            }
        });
    }
    // This isolate's canonical constants, through the getters (outside the
    // heap borrow: the getter is generated code, which allocates the first
    // time). They are permanent: they need no root during assembly. Before the lookup
    // below, because one can hold an `f<int>` that this isolate did not have yet.
    let mut canonical: crate::hash::HashMap<usize, i64> = crate::hash::HashMap::default();
    let mut tearoffs: crate::hash::HashMap<i64, i64> = crate::hash::HashMap::default();
    g.visit_values(|v| match *v {
        GValue::Constant(getter) => {
            canonical.entry(getter).or_insert_with(|| {
                // SAFETY: `getter` is the address of a generated getter without
                // arguments (registered by `dartforge_mark_constant`),
                // the same in all isolates of the process.
                let f = {
                    let dart_target: usize = getter;
                    move || -> i64 { dart_r0(dart_target) }
                };
                f()
            });
        }
        GValue::TearOff {
            code,
            typed_one,
            abi,
            metadata,
        } => {
            tearoffs.entry(code).or_insert_with(|| {
                adopt_tearoff(code);
                HEAP.with(|h| {
                    let mut heap = h.borrow_mut();
                    if let Some(t) = heap.registered_tearoff(code) {
                        return t;
                    }
                    let t = heap.new_closure(code, (0, false), typed_one, abi);
                    if metadata != 0 {
                        heap.set_metadata(t, i64::from(metadata));
                    }
                    heap.register_tearoff(code, t);
                    t
                })
            });
        }
        _ => {}
    });
    // The message types in this isolate's universe, and the nodes this isolate already has
    // as canonical objects: every `Type` and the instantiations of static functions
    // (outside the heap borrow).
    let type_ids = g.types.as_ref().map(MessageTypes::import);
    let mut canonical_nodes: crate::hash::HashMap<usize, i64> = crate::hash::HashMap::default();
    if let Some(ids) = &type_ids {
        for (i, (no, _)) in g.nodes.iter().enumerate() {
            if let GNode::Instance { cid, fields } = no
                && i64::from(*cid) == TYPE_CLASS
                && let Some((GValue::Word(k), _)) = fields.first()
            {
                canonical_nodes.insert(i, dartforge_rti_object_type(ids[*k as usize]));
            }
        }
    }
    for &(i, key) in &g.instantiations {
        if let Some(h) = CANONICAL_TEAROFFS.with(|m| m.borrow().get(&key).copied()) {
            canonical_nodes.insert(i, h);
        }
    }
    // Owning copies of the nodes, including attachments created outside the
    // heap borrow, last until the edges are linked and the indices rebuilt.
    let frame = HEAP.with(|heap| heap.borrow_mut().push_owning_frame(g.nodes.len()));
    // Rooted at once: nothing else may hold them.
    if !g.shared.is_empty() {
        HEAP.with(|heap| {
            let mut heap = heap.borrow_mut();
            // As in `WeakReference.target`: what already died must not come back.
            heap.arc_settle();
            for &(i, id) in &g.shared {
                if let Some(h) = heap.shared_object(id) {
                    heap.set_root(frame, i, h);
                    canonical_nodes.insert(i, h);
                }
            }
        });
    }
    let mut handles = vec![0i64; g.nodes.len()];
    for (i, (no, _)) in g.nodes.iter().enumerate() {
        if let Some(h) = allocate_attachment(no) {
            HEAP.with(|heap| heap.borrow_mut().set_root(frame, i, h));
            handles[i] = h;
        }
    }
    let (result, same_hashes) = HEAP.with(|heap| {
        let mut heap = heap.borrow_mut();
        for (i, (no, _)) in g.nodes.iter().enumerate() {
            if handles[i] != 0 {
                continue;
            }
            let h = match canonical_nodes.get(&i) {
                Some(&h) => h,
                None => match allocate_node(&mut heap, no) {
                    Some(h) => h,
                    None => continue,
                },
            };
            heap.set_root(frame, i, h);
            handles[i] = h;
        }
        let word = |v: &GValue, handles: &[i64]| -> i64 {
            match *v {
                GValue::Word(bits) => bits,
                GValue::No(i) => handles[i],
                GValue::Static(h) => h,
                GValue::Same(h) if same => h,
                GValue::Constant(getter) => canonical.get(&getter).copied().unwrap_or(0),
                GValue::TearOff { code, .. } => tearoffs.get(&code).copied().unwrap_or(0),
                // Outside the source isolate there is nothing to share: the
                // sender copies (`share` false) for another isolate.
                GValue::Same(_) => 0,
            }
        };
        // The views, after the bases (a view of a view waits for its own).
        loop {
            let mut pending_list = false;
            let mut progress = false;
            for (i, (no, _)) in g.nodes.iter().enumerate() {
                let GNode::View {
                    cid,
                    base,
                    offset,
                    len,
                } = no
                else {
                    continue;
                };
                if handles[i] != 0 {
                    continue;
                }
                let b = word(base, &handles);
                if b == 0 && matches!(base, GValue::No(_)) {
                    pending_list = true;
                    continue;
                }
                let h = heap
                    .new_view(*cid, b, *offset, *len)
                    .expect("runtime bug: message with a view past its base");
                heap.set_root(frame, i, h);
                handles[i] = h;
                progress = true;
            }
            if !pending_list || !progress {
                break;
            }
        }
        for (i, (no, meta)) in g.nodes.iter().enumerate() {
            if canonical_nodes.contains_key(&i) {
                continue;
            }
            let h = handles[i];
            if h == 0 {
                continue;
            }
            match no {
                GNode::Instance { fields, .. } => {
                    for (k, (v, is_ref_kind)) in fields.iter().enumerate() {
                        let bits = word(v, &handles);
                        heap.set_field(h, k, bits, *is_ref_kind);
                    }
                }
                GNode::Refs { refs, .. } if !refs.is_empty() => {
                    let new_ones: Vec<i64> = refs.iter().map(|v| word(v, &handles)).collect();
                    heap.write_refs(h, 1, &new_ones);
                }
                _ => {}
            }
            if *meta != 0 {
                let meta = match &type_ids {
                    Some(ids) if !matches!(no, GNode::Text(_)) => 1 + ids[(*meta - 1) as usize],
                    _ => *meta,
                };
                heap.set_metadata(h, meta);
            }
        }
        for &(i, id) in &g.shared {
            if !canonical_nodes.contains_key(&i) {
                heap.take_shared(handles[i], id);
            }
        }
        for &(i, k) in &g.lates {
            if !canonical_nodes.contains_key(&i) {
                heap.mark_late((handles[i], k));
            }
        }
        for edge in &g.weak {
            match edge {
                WeakEdge::Target(i, target) => {
                    heap.set_weak_target(handles[*i], word(target, &handles))
                }
                WeakEdge::Entry(i, key, value) => {
                    heap.set_ephemeron(handles[*i], word(key, &handles), word(value, &handles))
                }
            }
        }
        // A constant of this isolate may have another hash already, if the program was
        // reloaded between the two reads.
        let mut same_hashes = true;
        for (v, hash) in &g.hashes {
            let h = word(v, &handles);
            heap.give_identity_hash(h, *hash);
            same_hashes &= heap.read_identity_hash(h) == Some(*hash);
        }
        (word(&g.root, &handles), same_hashes)
    });
    if !same {
        // Before anything asks which function a closure is.
        let codes: Vec<i64> = HEAP.with(|heap| {
            let heap = heap.borrow();
            let closures = g.nodes.iter().zip(&handles);
            let closures = closures.filter(|((no, _), _)| {
                matches!(
                    no,
                    GNode::Instance {
                        cid: crate::layout::cid::CLOSURE,
                        ..
                    }
                )
            });
            closures
                .filter_map(|(_, &h)| Some(heap.closure(h)?.code))
                .collect()
        });
        codes.into_iter().for_each(adopt_tearoff);
    }
    // The instantiations that this isolate did not have are its constants now.
    for &(i, _) in &g.instantiations {
        dartforge_canonical_tearoff(handles[i]);
    }
    // Moved objects keep their hashes, and the tables made of them stay right.
    if !(g.moved && same_hashes) {
        redo_copied_indices(g, &handles);
        if dartforge_exception_pending() == 0 {
            redo_copied_expandos(g, &handles);
        }
    }
    HEAP.with(|heap| heap.borrow_mut().pop_frame(frame));
    result
}

/// An `Expando` keeps its entries by the identity hash of the keys, and the copies have
/// another: `dart:core` makes its table again (`_rehashObjects`), as the VM asks it to. It
/// runs no code of the program. Without an entry, the table has nothing to find.
fn redo_copied_expandos(g: &Graph, handles: &[i64]) {
    if !g
        .weak
        .iter()
        .any(|edge| matches!(edge, WeakEdge::Entry(..)))
    {
        return;
    }
    let expandos: Vec<i64> = EXPANDOS.with(|e| {
        let e = e.borrow();
        let copied = g.nodes.iter().zip(handles);
        let expando =
            |no: &GNode| matches!(no, GNode::Instance { cid, .. } if e.contains(&i64::from(*cid)));
        copied
            .filter(|((no, _), _)| expando(no))
            .map(|(_, &h)| h)
            .collect()
    });
    if expandos.is_empty() {
        return;
    }
    let Some(redo) = helper("_rehashObjects") else {
        return;
    };
    // The objects stay rooted in the frame of [`materialize`]; the list, in its own.
    let (frame, list) = HEAP.with(|heap| {
        let mut heap = heap.borrow_mut();
        let frame = heap.push_owning_frame(1);
        let list = heap.new_list(
            crate::layout::cid::LIST,
            expandos.len(),
            crate::lists::Element::General,
        );
        heap.set_root(frame, 0, list);
        heap.write_refs(list, 1, &expandos);
        (frame, list)
    });
    // `void _rehashObjects(List objects)`.
    dart_v1(redo, list);
    HEAP.with(|heap| heap.borrow_mut().pop_frame(frame));
}

/// Copied `_Map`/`_Set` and identity tables arrive with the source's `_index`, computed with
/// the identity hashes there (a copy gets its own, `heap.rs` `identity_hash`, unless
/// [`Reached::a_key_reads_identity_hashes`]): like the VM (`runtime/vm/object_graph_copy.cc`,
/// `CopyLinkedHashBase` + `_rehashObjects`), the index is rebuilt at the destination
/// when some key may have another hash. The decision and the rebuild belong to
/// Dart (`_dartforgeRebuildCopiedIndex`, `native_sdk/collection/
/// compact_hash.dart`): -1 for an object that is none of them (the whole class
/// is left out from then on). The nodes stay rooted in the
/// frame of [`materialize`].
///
/// The helper is looked up only for a copied object: a module without ports
/// leaves it out (`lower/dynamic_invocation.rs`).
fn redo_copied_indices(g: &Graph, handles: &[i64]) {
    let mut others: crate::hash::HashSet<i32> = crate::hash::HashSet::default();
    let mut redo: Option<usize> = None;
    for (i, (no, _)) in g.nodes.iter().enumerate() {
        let GNode::Instance { cid, .. } = no else {
            continue;
        };
        if handles[i] == 0 || others.contains(cid) {
            continue;
        }
        if redo.is_none() {
            let Some(f) = helper("_dartforgeRebuildCopiedIndex") else {
                return;
            };
            redo = Some(f);
        }
        // SAFETY: registered by `dart:_compact_hash` with the signature
        // `(Object) -> int`.
        let dart_target = redo.unwrap_or_default();
        if dart_r1(dart_target, handles[i]) < 0 {
            others.insert(*cid);
        }
        if dartforge_exception_pending() != 0 {
            return;
        }
    }
}

// ---------------------------------------------------------------------------
// The port registry and the isolate queue.

#[cfg(test)]
mod tests_owners_materialization {
    use super::*;

    #[test]
    fn a_part_of_a_message_has_only_what_its_value_reaches() {
        let instance = |cid: i32, to: &[usize]| {
            let fields = to.iter().map(|&i| (GValue::No(i), true)).collect();
            (GNode::Instance { cid, fields }, 0)
        };
        let text = GNode::Text(Text::from_rust_str("text"));
        let table = |cid: i64| (cid, MethodTable::from([[cid, 0]]));
        let whole = Graph {
            nodes: vec![
                // The list of the message.
                instance(900, &[1, 2, 2, 3]),
                instance(901, &[1, 4]),
                // The value: a cycle and a text that come before and after it.
                instance(902, &[4, 5, 2]),
                (GNode::FromRuntime { cid: 903, id: 7 }, 0),
                (text, 0),
                instance(902, &[2]),
                // Only the entry of node 5 reaches these, one through the other.
                instance(904, &[]),
                instance(905, &[]),
                // And this one, by a key that is no node.
                instance(906, &[]),
            ],
            types: Some(MessageTypes::default()),
            tables: vec![table(900), table(901), table(902)],
            lates: vec![(1, 0), (2, 1), (5, 0)],
            instantiations: vec![(1, (10, 11)), (5, (12, 13))],
            weak: vec![
                WeakEdge::Target(5, GValue::No(1)),
                WeakEdge::Target(5, GValue::No(4)),
                WeakEdge::Target(1, GValue::No(4)),
                WeakEdge::Entry(5, GValue::No(6), GValue::No(7)),
                WeakEdge::Entry(5, GValue::No(2), GValue::No(6)),
                WeakEdge::Entry(5, GValue::No(3), GValue::Word(0)),
                WeakEdge::Entry(5, GValue::Constant(0), GValue::No(8)),
            ],
            shared: vec![(1, 31), (5, 32)],
            hashes: vec![(GValue::No(1), 21), (GValue::No(4), 22)],
            ..Graph::bare(Vec::new(), GValue::No(0))
        };
        let part = whole.clone().part(GValue::No(2));
        assert!(matches!(part.root, GValue::No(0)));
        let GNode::Instance { cid: 902, fields } = &part.nodes[0].0 else {
            panic!("{:?}", part.nodes);
        };
        let to: Vec<_> = (fields.iter())
            .map(|(v, _)| match v {
                GValue::No(i) => *i,
                _ => usize::MAX,
            })
            .collect();
        assert_eq!(to, [1, 2, 0]);
        assert!(matches!(part.nodes[1].0, GNode::Text(_)));
        assert!(
            matches!(&part.nodes[2].0, GNode::Instance { cid: 902, fields }
            if matches!(fields[..], [(GValue::No(0), true)]))
        );
        assert_eq!(part.nodes.len(), 6);
        assert_eq!(part.lates, [(0, 1), (2, 0)]);
        assert_eq!(part.instantiations, [(2, (12, 13))]);
        assert_eq!(part.shared, [(2, 32)]);
        assert!(matches!(
            part.weak[..],
            [
                WeakEdge::Target(2, GValue::No(1)),
                WeakEdge::Entry(2, GValue::No(3), GValue::No(4)),
                WeakEdge::Entry(2, GValue::No(0), GValue::No(3)),
                WeakEdge::Entry(2, GValue::Constant(0), GValue::No(5)),
            ]
        ));
        assert!(matches!(part.hashes[..], [(GValue::No(1), 22)]));
        assert!(part.types.is_some());
        // A value outside the nodes takes none along.
        let none = whole.part(GValue::Word(0));
        assert!(matches!(none.root, GValue::Word(0)));
        assert!(none.nodes.is_empty() && none.tables.is_empty() && none.lates.is_empty());
        assert!(none.weak.is_empty() && none.instantiations.is_empty() && none.hashes.is_empty());
        assert!(none.types.is_none());
    }

    #[test]
    fn closed_queue_discards_graph_without_querying_dead_handle() {
        let previous = HEAP.with(|h| h.replace(Heap::new(true)));
        let queue = QUEUE.with(|f| f.clone());
        let (frame, text) = HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.enable_arc();
            let frame = h.push_owning_frame(1);
            let text = h.allocate_str("do not publish");
            h.set_root(frame, 0, text);
            (frame, text)
        });
        let graph = copy_to_graph(text, Carry::Share).ok().unwrap();
        close_isolate_ports();
        HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.pop_frame(frame);
            h.collect();
            assert!(!h.is_live_object(text));
        });
        post_to_queue(&queue, 123, graph);
        assert!(queue.messages.lock().unwrap().normal.is_empty());
        HEAP.with(|h| {
            h.replace(previous);
        });
    }

    /// Two reloads change a class while a message with an object of it waits.
    #[test]
    fn a_message_that_waits_takes_the_layouts_of_the_destination() {
        const CLASS: i64 = 70_001;
        let previous = HEAP.with(|h| h.replace(Heap::new(false)));
        let object = HEAP.with(|h| {
            let mut h = h.borrow_mut();
            let fields = [1, 2, 3].map(|v| (smi::of(v).unwrap(), true));
            let object = h.new_object(CLASS, &fields);
            h.mark_late((object, 1));
            h.mark_late((object, 2));
            object
        });
        let graph = copy_to_graph(object, Carry::Share).ok().unwrap();
        // The first one exchanges the last two and adds a field; the second one takes the
        // first field away.
        for plan in [&[1, CLASS, 4, 0, -1, 2, 1][..], &[1, CLASS, 3, 1, 2, 3][..]] {
            // SAFETY: the words of the plan.
            unsafe { dartforge_set_migration(plan.as_ptr(), plan.len() as i64) };
        }
        apply_pending_migration();
        let read = |object: i64| {
            HEAP.with(|h| {
                let h = h.borrow();
                let fields = h.object(object).unwrap().to_vec();
                let late = [0, 1, 2].map(|i| h.late_initialized((object, i)));
                (fields.iter().map(|f| f.0).collect::<Vec<_>>(), late)
            })
        };
        let words = vec![0, smi::of(3).unwrap(), smi::of(2).unwrap()];
        let expected = (words, [false, true, true]);
        assert_eq!(read(object), expected);
        let arrived = materialize(&graph);
        assert_ne!(arrived, object);
        assert_eq!(read(arrived), expected);
        HEAP.with(|h| {
            h.replace(previous);
        });
    }

    /// The handler of a native port has no heap to call the getter of a constant in.
    #[test]
    fn native_port_receives_the_contents_of_a_constant() {
        let previous = HEAP.with(|h| h.replace(Heap::new(false)));
        let list = HEAP.with(|h| {
            let mut h = h.borrow_mut();
            let list = h.new_list(crate::layout::cid::LIST, 1, crate::lists::Element::General);
            h.write_refs(list, 1, &[smi::of(7).unwrap()]);
            h.mark_constant(list, 16);
            list
        });
        let sent = |carry| copy_to_graph(list, carry).ok().unwrap();
        assert!(matches!(sent(Carry::Copy).root, GValue::Constant(16)));
        let Portable::List(items) = sent(Carry::Native).to_portable() else {
            panic!("not a list")
        };
        assert_eq!(items[0].int(), Some(7));
        HEAP.with(|h| {
            h.replace(previous);
        });
    }

    /// A literal of a module without static objects is one object in each isolate, and the
    /// literal of the other one where a message takes it. Any other string is a new one.
    #[test]
    fn a_literal_arrives_as_the_literal_of_the_destination() {
        for arc in [false, true] {
            let heap = || {
                let mut heap = Heap::new(arc);
                if arc {
                    heap.enable_arc();
                }
                heap
            };
            let previous = HEAP.with(|h| h.replace(heap()));
            for text in ["a literal of no image", "a literal of no image \u{101}"] {
                let text = Text::from_rust_str(text);
                let sent = |h| copy_to_graph(h, Carry::Copy).ok().unwrap();
                let (literal, made) = HEAP.with(|h| {
                    let mut h = h.borrow_mut();
                    (
                        h.string_literal(text.view()),
                        h.allocate_string(text.view()),
                    )
                });
                let (literal, made) = (sent(literal), sent(made));
                let source = HEAP.with(|h| h.replace(heap()));
                let arrived = materialize(&literal);
                let own = HEAP.with(|h| h.borrow_mut().string_literal(text.view()));
                assert_eq!(arrived, own);
                assert_eq!(materialize(&literal), own);
                let copy = materialize(&made);
                assert_ne!(copy, own);
                HEAP.with(|h| {
                    let mut h = h.borrow_mut();
                    h.collect();
                    assert!(h.is_live_object(own) && !h.is_live_object(copy));
                });
                HEAP.with(|h| h.replace(source));
            }
            HEAP.with(|h| h.replace(previous));
        }
    }

    #[test]
    fn an_outer_scope_of_a_closure_is_found_one_turn_later() {
        use crate::layout::{cid, scopes_word};
        const INNER: i64 = 9_000_003;
        const OUTER: i64 = 9_000_004;
        const DEEP: i64 = 9_000_005;
        const BOX: i64 = 9_000_006;
        let previous = HEAP.with(|h| h.replace(Heap::new(true)));
        let classes = |last: i64| {
            let (frame, list) = HEAP.with(|h| {
                let mut h = h.borrow_mut();
                let frame = h.push_frame_with_slots(5);
                let [inner, outer, deep] = [(0, INNER), (1, OUTER), (2, DEEP)].map(|(slot, c)| {
                    let object = h.new_object(c, &[(0, false)]);
                    h.set_root(frame, slot, object);
                    object
                });
                let context = h.new_object(
                    i64::from(cid::CONTEXT),
                    &[(inner, true), (outer, true), (last, false)],
                );
                h.set_root(frame, 3, context);
                let beside = h.new_object(BOX, &[(deep, true)]);
                h.set_root(frame, 4, beside);
                (frame, h.ref_list(cid::LIST, &[context, beside]))
            });
            let nodes = copy_to_graph(list, Carry::Share).ok().unwrap().nodes;
            HEAP.with(|h| h.borrow_mut().pop_frame(frame));
            // The context points at the nodes, whenever they were found.
            let GNode::Instance { fields, .. } = &nodes[1].0 else {
                panic!("the context has fields");
            };
            let class = |i: usize| match &nodes[i].0 {
                GNode::Instance { cid, .. } => i64::from(*cid),
                _ => 0,
            };
            for (field, expected) in fields.iter().zip([INNER, OUTER]) {
                assert!(matches!(field.0, GValue::No(i) if class(i) == expected));
            }
            assert!(matches!(fields[2], (GValue::Word(word), false) if word == last));
            [3, 4, 5].map(class)
        };
        assert_eq!(classes(7), [INNER, OUTER, DEEP]);
        let word = |turns: &[usize]| scopes_word(turns).expect("more than one turn");
        assert_eq!(classes(word(&[0, 1])), [INNER, DEEP, OUTER]);
        assert_eq!(classes(word(&[1, 0])), [DEEP, INNER, OUTER]);
        HEAP.with(|h| {
            h.replace(previous);
        });
    }

    /// What the isolates of the VM share is one object when it comes back.
    #[test]
    fn a_message_brings_back_what_the_isolates_share() {
        use crate::layout::cid;
        const PLAIN: i64 = 9_000_012;
        const DEEP: i64 = 9_000_013;
        register_unsendable_class(DEEP, "I");
        let previous = HEAP.with(|h| h.replace(Heap::new(true)));
        let (frame, [text, deep, plain, list]) = HEAP.with(|h| {
            let mut h = h.borrow_mut();
            let frame = h.push_frame_with_slots(4);
            let text = h.allocate_str("text");
            h.set_root(frame, 0, text);
            let deep = h.new_object(DEEP, &[(text, true)]);
            h.set_root(frame, 1, deep);
            let plain = h.new_object(PLAIN, &[(deep, true)]);
            h.set_root(frame, 2, plain);
            let list = h.ref_list(cid::LIST, &[text, deep, plain]);
            h.set_root(frame, 3, list);
            (frame, [text, deep, plain, list])
        });
        // A control message shares neither.
        let control = copy_to_graph(list, Carry::Control).ok().unwrap();
        assert!(control.shared.is_empty());
        let copy = materialize(&control);
        HEAP.with(|h| {
            let h = h.borrow();
            let copies = match h.list_elements(copy) {
                crate::lists::RefElements::General(e) => e.to_vec(),
                _ => panic!("a list of objects"),
            };
            assert!(h.strings_equal(copies[0], text) && !h.identical_one(copies[0], text));
            assert!(copies[1] != deep && copies[2] != plain);
        });
        let graph = copy_to_graph(list, Carry::Copy).ok().unwrap();
        let [(_, id)] = graph.shared[..] else {
            panic!("{:?}", graph.shared);
        };
        let copy = materialize(&graph);
        HEAP.with(|h| {
            let mut h = h.borrow_mut();
            let copies = match h.list_elements(copy) {
                crate::lists::RefElements::General(e) => e.to_vec(),
                _ => panic!("a list of objects"),
            };
            assert!(copies[0] != text && h.identical_one(copies[0], text));
            assert_eq!(h.metadata(copies[0]), 0);
            assert!(copies[1] == deep && copies[2] != plain);
            // A string with the same units is another one.
            let equal = h.allocate_str("text");
            h.share_text(equal);
            assert!(h.strings_equal(equal, text) && !h.identical_one(equal, text));
            (1..4).for_each(|i| h.set_root(frame, i, 0));
            h.collect();
            assert_eq!(h.shared_object(id), None);
            h.pop_frame(frame);
        });
        HEAP.with(|h| {
            h.replace(previous);
        });
        IMMUTABLE.with(|i| i.borrow_mut().remove(&DEEP));
    }

    /// A copy has the identity hashes of the original only when the hash code of a key may
    /// come from one.
    #[test]
    fn the_identity_hashes_go_with_the_keys_that_read_them() {
        use crate::layout::cid;
        const PLAIN: i64 = 9_000_007;
        const OWN: i64 = 9_000_008;
        const MAP: i64 = 9_000_009;
        const CUSTOM: i64 = 9_000_010;
        const ENTRY: i64 = 9_000_011;
        register_unsendable_class(OWN, "Q");
        register_unsendable_class(MAP, "X 2");
        register_unsendable_class(CUSTOM, "H 2");
        register_unsendable_class(ENTRY, "Y");
        let previous = HEAP.with(|h| h.replace(Heap::new(true)));
        // How many hashes go with a table of one entry whose key is of class `key` and holds
        // an object whose hash was read.
        let hashes = |table: i64, key: i64| {
            let (frame, table) = HEAP.with(|h| {
                let mut h = h.borrow_mut();
                let frame = h.push_frame_with_slots(3);
                let read = h.new_object(PLAIN, &[(0, false)]);
                h.set_root(frame, 0, read);
                h.identity_hash(read).expect("object");
                let key = if key == 0 {
                    h.allocate_str("key")
                } else {
                    h.new_object(key, &[(read, true)])
                };
                h.set_root(frame, 1, key);
                let held = if table == ENTRY {
                    key
                } else {
                    h.ref_list(cid::LIST, &[key, read])
                };
                h.set_root(frame, 2, held);
                (frame, h.new_object(table, &[(held, true)]))
            });
            let graph = copy_to_graph(table, Carry::Copy).ok().unwrap();
            HEAP.with(|h| h.borrow_mut().pop_frame(frame));
            graph.hashes.len()
        };
        for (table, key, expected) in [
            (PLAIN, OWN, 0),
            (MAP, 0, 0),
            (MAP, PLAIN, 0),
            (MAP, OWN, 1),
            (CUSTOM, 0, 0),
            (CUSTOM, PLAIN, 1),
            (ENTRY, PLAIN, 1),
        ] {
            assert_eq!(hashes(table, key), expected, "{table} {key}");
        }
        HASHES.with(|t| {
            let mut t = t.borrow_mut();
            for class in [OWN, MAP, CUSTOM, ENTRY] {
                t.remove(&class);
            }
        });
        OUTSIDE.with(|o| o.borrow_mut().remove(&MAP));
        HEAP.with(|h| {
            h.replace(previous);
        });
    }

    /// A `StringBuffer` writes into the string that it holds, so its copy has one of its own;
    /// the other strings are shared, also those of its other fields.
    #[test]
    fn the_text_an_object_writes_into_is_copied() {
        const BUFFER: i64 = 9_000_001;
        const OTHER: i64 = 9_000_002;
        register_unsendable_class(BUFFER, "B");
        let previous = HEAP.with(|h| h.replace(Heap::new(true)));
        let nodes = |class: i64| {
            let (frame, list) = HEAP.with(|h| {
                let mut h = h.borrow_mut();
                let frame = h.push_frame_with_slots(3);
                let text = h.allocate_str("written");
                h.set_root(frame, 0, text);
                let name = h.allocate_str("a field of a subclass");
                h.set_root(frame, 1, name);
                let object = h.new_object(class, &[(text, true), (name, true)]);
                h.set_root(frame, 2, object);
                let after = h.new_object(OTHER, &[(name, true)]);
                h.set_root(frame, 0, after);
                (
                    frame,
                    h.ref_list(crate::layout::cid::LIST, &[object, after]),
                )
            });
            let nodes = copy_to_graph(list, Carry::Share).ok().unwrap().nodes;
            HEAP.with(|h| h.borrow_mut().pop_frame(frame));
            nodes
        };
        // The list, the object, the one after it, and the text.
        let buffer = nodes(BUFFER);
        assert!(matches!(&buffer[1].0, GNode::Instance { fields, .. }
            if matches!(fields[..], [(GValue::No(3), true), (GValue::Same(_), true)])));
        assert!(matches!(&buffer[2].0, GNode::Instance { cid, .. } if i64::from(*cid) == OTHER));
        assert!(matches!(&buffer[3].0, GNode::Text(t) if t.to_dart_string() == "written"));
        let other = nodes(OTHER);
        assert_eq!(other.len(), 3);
        assert!(matches!(&other[1].0, GNode::Instance { fields, .. }
            if fields.iter().all(|f| matches!(f.0, GValue::Same(_)))));
        WRITES_ITS_TEXT.with(|w| w.borrow_mut().remove(&BUFFER));
        HEAP.with(|h| {
            h.replace(previous);
        });
    }

    #[test]
    fn sender_with_old_clone_does_not_publish_after_shutdown() {
        let queue = QUEUE.with(|f| f.clone());
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
        let free = barrier.clone();
        let dest = queue.clone();
        let sender = std::thread::spawn(move || {
            free.wait();
            post_to_queue(&dest, 123, Graph::bare(Vec::new(), GValue::Word(0)));
        });
        close_isolate_ports();
        barrier.wait();
        sender.join().unwrap();
        let m = queue.messages.lock().unwrap();
        assert!(m.closed && m.normal.is_empty());
    }

    #[test]
    fn isolate_shutdown_releases_pending_message_owners() {
        let previous = HEAP.with(|h| h.replace(Heap::new(true)));
        let (frame, text) = HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.enable_arc();
            let frame = h.push_owning_frame(1);
            let text = h.allocate_str("unserved message");
            h.set_root(frame, 0, text);
            (frame, text)
        });
        let port = dartforge_native_DartForge_port_open(0);
        assert_eq!(dartforge_native_DartForge_port_send(port, text), 0);
        assert_eq!(dartforge_native_DartForge_port_send(port, text), 0);
        HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.pop_frame(frame);
            h.collect();
            assert!(h.is_live_object(text));
        });
        close_isolate_ports();
        QUEUE.with(|f| assert!(f.messages.lock().unwrap().normal.is_empty()));
        HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.collect();
            assert!(!h.is_live_object(text));
        });
        HEAP.with(|h| {
            h.replace(previous);
        });
    }

    extern "C" fn verify_message(_: i64) -> i64 {
        let value = dartforge_native_DartForge_current_message();
        HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.collect();
            let text = h.words(value)[1];
            assert_eq!(h.words(value)[2], text);
            assert_eq!(
                h.text(text).unwrap().to_dart_string(),
                "aliases in the queue"
            );
        });
        0
    }

    #[test]
    fn shared_aliases_pass_from_queue_to_dispatch_without_residual_owner() {
        let previous = HEAP.with(|h| h.replace(Heap::new(true)));
        let (frame, text, list, dispatcher) = HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.enable_arc();
            let frame = h.push_owning_frame(1);
            let text = h.allocate_str("aliases in the queue");
            h.set_root(frame, 0, text);
            let list = h.new_list(crate::layout::cid::LIST, 2, crate::lists::Element::General);
            h.write_refs(list, 1, &[text, text]);
            h.set_root(frame, 0, list);
            let dispatcher = h.new_closure(123, (0, false), 0, 0);
            (frame, text, list, dispatcher)
        });
        dartforge_native_DartForge_ports_dispatcher(dispatcher);
        let port = dartforge_native_DartForge_port_open(0);
        assert_eq!(dartforge_native_DartForge_port_send(port, list), 0);
        HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.pop_frame(frame);
            h.collect();
            assert!(!h.is_live_object(list) && h.is_live_object(text));
        });
        assert_eq!(dispatch_next(verify_message), Some(true));
        dartforge_native_DartForge_port_close(port);
        dartforge_native_DartForge_ports_dispatcher(0);
        HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.collect();
            assert!(!h.is_live_object(text));
            assert!(!h.is_live_object(dispatcher));
        });
        HEAP.with(|h| {
            h.replace(previous);
        });
    }

    #[test]
    fn shared_text_in_queue_survives_without_sender_owner() {
        let previous = HEAP.with(|h| h.replace(Heap::new(true)));
        let (frame, text) = HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.enable_arc();
            let frame = h.push_owning_frame(1);
            let text = h.allocate_str("shared message");
            h.set_root(frame, 0, text);
            (frame, text)
        });
        let port = dartforge_native_DartForge_port_open(0);
        assert_eq!(dartforge_native_DartForge_port_send(port, text), 0);
        HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.pop_frame(frame);
            h.collect();
            assert!(
                h.is_live_object(text),
                "the queue must keep the shared owner"
            );
        });
        dartforge_native_DartForge_port_close(port);
        extern "C" fn ignore(_: i64) -> i64 {
            0
        }
        assert_eq!(dispatch_next(ignore), Some(false));
        HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.collect();
            assert!(
                !h.is_live_object(text),
                "discarding the message must release its owner"
            );
        });
        HEAP.with(|h| {
            h.replace(previous);
        });
    }

    /// A copy takes what a weak object holds only when something else of the message reaches
    /// it; the last message of `Isolate.exit` takes all, with the identity hashes.
    #[test]
    fn weak_objects_hold_what_the_message_reaches_and_at_exit_everything() {
        let previous = HEAP.with(|h| h.replace(Heap::new(false)));
        let (frame, alone, with_key, key_hash) = HEAP.with(|h| {
            let mut h = h.borrow_mut();
            let frame = h.push_owning_frame(6);
            let objects: Vec<i64> = (0..4)
                .map(|i| {
                    let o = h.new_object(1000, &[]);
                    h.set_root(frame, i, o);
                    o
                })
                .collect();
            let [weak, entry, key, value] = objects[..] else {
                unreachable!()
            };
            h.set_weak_target(weak, key);
            h.set_ephemeron(entry, key, value);
            let key_hash = h.identity_hash(key).unwrap();
            let mut list = |items: &[i64], slot: usize| {
                let l = h.new_list(
                    crate::layout::cid::LIST,
                    items.len(),
                    crate::lists::Element::General,
                );
                h.set_root(frame, slot, l);
                h.write_refs(l, 1, items);
                l
            };
            (
                frame,
                list(&[weak, entry], 4),
                list(&[weak, entry, key], 5),
                key_hash,
            )
        });
        let edges = |root: i64, carry: Carry| copy_to_graph(root, carry).ok().unwrap().weak.len();
        assert_eq!(edges(alone, Carry::Copy), 0);
        assert_eq!(edges(alone, Carry::Share), 0);
        assert_eq!(edges(with_key, Carry::Copy), 2);
        assert_eq!(edges(with_key, Carry::Share), 2);
        for (root, carry, kept) in [(with_key, Carry::Copy, false), (alone, Carry::Move, true)] {
            let graph = copy_to_graph(root, carry).ok().unwrap();
            let moved = materialize(&graph);
            HEAP.with(|h| {
                let mut h = h.borrow_mut();
                let [weak, entry] = [1, 2].map(|i| h.words(moved)[i]);
                let target = h.weak_refs[&weak];
                let (key, value) = h.ephemerons[&entry];
                assert_eq!(key, target);
                assert!(h.is_live_object(value));
                assert_eq!(h.identity_hash(key) == Some(key_hash), kept);
            });
        }
        HEAP.with(|h| h.borrow_mut().pop_frame(frame));
        HEAP.with(|h| {
            h.replace(previous);
        });
    }

    #[test]
    fn cyclic_graph_with_aliases_preserves_nodes_until_edges_are_linked() {
        let previous = HEAP.with(|h| h.replace(Heap::new(true)));
        let frame = HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.enable_arc();
            h.push_owning_frame(1)
        });
        let nodes = vec![
            (
                GNode::Refs {
                    cid: crate::layout::cid::LIST,
                    word0: 2,
                    refs: vec![GValue::No(1), GValue::No(1)],
                },
                0,
            ),
            (
                GNode::Refs {
                    cid: crate::layout::cid::LIST,
                    word0: 1,
                    refs: vec![GValue::No(0)],
                },
                0,
            ),
        ];
        let graph = Graph {
            origin: isolate_id(),
            ..Graph::bare(nodes, GValue::No(0))
        };
        let root = materialize(&graph);
        HEAP.with(|h| {
            let mut h = h.borrow_mut();
            h.set_root(frame, 0, root);
            h.collect();
            let child = h.words(root)[1];
            assert_eq!(h.words(root)[2], child);
            assert_eq!(h.words(child)[1], root);
            h.pop_frame(frame);
            h.collect();
            assert!(!h.is_live_object(root) && !h.is_live_object(child));
        });
        HEAP.with(|h| {
            h.replace(previous);
        });
    }
}

/// A message in an isolate's queue.
struct Message {
    port: i64,
    graph: Graph,
    /// Tokens of the receiving heap for each `Same` occurrence.
    owners: Vec<u64>,
    arrival: crate::clock::Instant,
}

/// The messages of an isolate: those of the Dart ports and those of the control
/// port (the VM's OOB ones: `pause`, `kill`, `ping`…), which the runtime serves
/// before the others.
#[derive(Default)]
struct Queues {
    /// Protected by the same mutex as publication: old clones do not reopen the queue.
    closed: bool,
    normal: std::collections::VecDeque<Message>,
    control: std::collections::VecDeque<Graph>,
    /// Requests to run at the safepoint (the publication of a JIT
    /// reload), served with the control messages, between one event and the next.
    safepoints: std::collections::VecDeque<SafepointRequest>,
    /// The isolate's thread is blocked (or about to block) in [`wait_message`]:
    /// only then does an ordinary message need to wake it.
    waiting: bool,
}

/// A request to run at the isolate's safepoint: the function receives the datum
/// and `1` when it runs at the safepoint, or `0` when the isolate ended without
/// serving it (the request is discarded, and the requester gets to know).
pub type SafepointRequest = (extern "C" fn(usize, i32), usize);

/// The message queue of an isolate; any thread posts to it.
pub struct IsolateQueue {
    id: u64,
    messages: std::sync::Mutex<Queues>,
    sig_num: std::sync::Condvar,
    /// The timed wait on macOS (see [`Waker`]).
    waker: Waker,
    /// Synchronized installation: senders borrow under this lock; only the owner clones.
    native_pump: NativePumpSlot<NativePump>,
    /// The address of the context of the isolate's thread
    /// (`heap::Context`), or 0 after it ended. A control message
    /// puts a request there ([`request_interrupt`]): the generated code finds it at the
    /// safepoint of each loop iteration and at the entry of each function that calls
    /// another, and the runtime serves the control without
    /// waiting for the next event — an immediate `kill` or `ping` reach
    /// an isolate stuck in a loop without events, like the VM's stack
    /// check. The mutex guarantees nobody writes after the thread zeroed it.
    interrupt: std::sync::Mutex<usize>,
}

impl IsolateQueue {
    /// Wakes the isolate's thread: the `Condvar` and, on macOS, the waker.
    fn notify(&self) {
        self.sig_num.notify_one();
        self.waker.wake();
        self.native_pump.notify(|pump| pump.notify());
    }

    /// After an ordinary message was queued (with the queue's mutex already
    /// released): the thread is only woken when [`wait_message`] said it waits —
    /// a busy thread looks at the queue before it waits again, and on macOS a
    /// trigger nobody waits for would only make the next wait return at once.
    /// A native pump waits outside [`wait_message`]: it is always told.
    fn notify_posted(&self, waiting: bool) {
        if waiting {
            self.sig_num.notify_one();
            self.waker.wake();
        }
        self.native_pump.notify(|pump| pump.notify());
    }
}

/// The event loop's timed wait on macOS: a `kqueue` with an
/// `EVFILT_USER` that the notification triggers and the deadline in the `kevent` `timeout`, like
/// the VM's event handler (`eventhandler_macos.cc`, `Poll`). The
/// `Condvar`'s `pthread_cond_timedwait` overshoots the deadline by the kernel's
/// coalescing slack: 200 timers of 5 ms took 5.9 s versus 1.5 s in the
/// VM (the probe `tools/probes/timer_precision.dart`), and
/// `corpus/native/33_mensagens_de_controle` timed out. Outside macOS
/// the `Condvar` is already precise and the waker does nothing.
struct Waker {
    #[cfg(target_vendor = "apple")]
    kq: i32,
}

#[cfg(target_vendor = "apple")]
#[repr(C)]
struct WakerEvent {
    ident: usize,
    filter_obj: i16,
    flag_bits: u16,
    fd_flags: u32,
    data: isize,
    udata: *mut std::ffi::c_void,
}

#[cfg(target_vendor = "apple")]
#[repr(C)]
struct WakerDeadline {
    seconds: i64,
    nanos: i64,
}

#[cfg(target_vendor = "apple")]
unsafe extern "C" {
    #[link_name = "kqueue"]
    fn waker_kqueue() -> i32;
    #[link_name = "kevent"]
    fn waker_kevent(
        kq: i32,
        changes: *const WakerEvent,
        nm: i32,
        events: *mut WakerEvent,
        ne: i32,
        wait_entry: *const WakerDeadline,
    ) -> i32;
    #[link_name = "close"]
    fn waker_close(fd: i32) -> i32;
}

#[cfg(target_vendor = "apple")]
impl Waker {
    const ACTIVE: bool = true;
    const EVFILT_USER: i16 = -10;
    const EV_ADD: u16 = 0x1;
    const EV_CLEAR: u16 = 0x20;
    const NOTE_TRIGGER: u32 = 0x0100_0000;

    fn event(flag_bits: u16, fd_flags: u32) -> WakerEvent {
        WakerEvent {
            ident: 1,
            filter_obj: Self::EVFILT_USER,
            flag_bits,
            fd_flags,
            data: 0,
            udata: std::ptr::null_mut(),
        }
    }

    fn new() -> Waker {
        // SAFETY: creates the kqueue; the event lives during the call.
        let kq = unsafe { waker_kqueue() };
        if kq < 0 {
            panic!("failed to create the event loop kqueue");
        }
        let ev = Self::event(Self::EV_ADD | Self::EV_CLEAR, 0);
        // SAFETY: the change lives during the call.
        if unsafe { waker_kevent(kq, &ev, 1, std::ptr::null_mut(), 0, std::ptr::null()) } == -1 {
            panic!("failed to register the event loop waker");
        }
        Waker { kq }
    }

    fn wake(&self) {
        let ev = Self::event(0, Self::NOTE_TRIGGER);
        // SAFETY: the change lives during the call; the kqueue belongs to this isolate.
        unsafe { waker_kevent(self.kq, &ev, 1, std::ptr::null_mut(), 0, std::ptr::null()) };
    }

    fn wait_for(&self, deadline: std::time::Duration) {
        let ts = WakerDeadline {
            seconds: deadline.as_secs() as i64,
            nanos: i64::from(deadline.subsec_nanos()),
        };
        let mut ev = Self::event(0, 0);
        // SAFETY: an output event; the deadline lives during the call.
        unsafe { waker_kevent(self.kq, std::ptr::null(), 0, &mut ev, 1, &ts) };
    }
}

#[cfg(target_vendor = "apple")]
impl Drop for Waker {
    fn drop(&mut self) {
        // SAFETY: the kqueue belongs to this waker.
        unsafe { waker_close(self.kq) };
    }
}

#[cfg(not(target_vendor = "apple"))]
impl Waker {
    const ACTIVE: bool = false;
    fn new() -> Waker {
        Waker {}
    }
    fn wake(&self) {}
    fn wait_for(&self, _deadline: std::time::Duration) {}
}

/// Zeroes the address of the context when the thread ends (before
/// the memory of its `thread_local`s is freed).
struct InterruptGuard(std::sync::Arc<IsolateQueue>);

impl Drop for InterruptGuard {
    fn drop(&mut self) {
        *self.0.interrupt.lock().unwrap_or_else(|e| e.into_inner()) = 0;
    }
}

/// A native service: receives (port, graph) on the sender's thread.
pub type NativeService = std::sync::Arc<dyn Fn(i64, Graph) + Send + Sync>;

enum Owner {
    Isolate(std::sync::Arc<IsolateQueue>),
    /// The control port of an isolate (`Isolate.controlPort`).
    Control(std::sync::Arc<IsolateQueue>),
    Native(NativeService),
}

fn rec() -> &'static std::sync::Mutex<crate::hash::HashMap<i64, Owner>> {
    static R: std::sync::OnceLock<std::sync::Mutex<crate::hash::HashMap<i64, Owner>>> =
        std::sync::OnceLock::new();
    R.get_or_init(Default::default)
}

fn next_port_id() -> i64 {
    static NEXT_ID: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(1);
    NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

thread_local! {
    static QUEUE: std::sync::Arc<IsolateQueue> = {
        static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let target = crate::heap::CONTEXT.with(|c| std::ptr::from_ref(c) as usize);
        let queue = std::sync::Arc::new(IsolateQueue {
            id: NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            messages: std::sync::Mutex::new(Queues::default()),
            sig_num: std::sync::Condvar::new(),
            waker: Waker::new(),
            native_pump: NativePumpSlot::new(),
            interrupt: std::sync::Mutex::new(target),
        });
        let guard = InterruptGuard(queue.clone());
        INTERRUPT_GUARD.with(|g| *g.borrow_mut() = Some(guard));
        queue
    };
    /// Zeroes the address of the context at the end of the thread.
    static INTERRUPT_GUARD: RefCell<Option<InterruptGuard>> = const { RefCell::new(None) };
    /// Open ports of this isolate → whether they keep the isolate alive.
    static OPEN_PORTS: RefCell<crate::hash::HashMap<i64, bool>> = RefCell::new(crate::hash::HashMap::default());
    /// The message being dispatched: (port, value), the value rooted. The port is 0
    /// without a message and once somebody asked for the value.
    static CURRENT: RefCell<(i64, i64)> = const { RefCell::new((0, 0)) };
    /// The Dart dispatcher (`_RawReceivePort._dispatch`), rooted.
    static DISPATCHER: RefCell<i64> = const { RefCell::new(0) };
}

/// Global runtime roots for the ports (negative ids outside the range
/// of the timers of `events.rs`).
const DISPATCHER_ROOT: i64 = -0x7000_0000_0000;
const MESSAGE_ROOT: i64 = -0x7000_0000_0001;

fn isolate_id() -> u64 {
    QUEUE.with(|f| f.id)
}

/// Posts `graph` to the port `port`: in the owner isolate's queue, or in the
/// native service. Closed or nonexistent port: the message is discarded,
/// as in the VM. An ordinary message to a control port asks for nothing, and waits in
/// the queue of the events as any other: the requests arrive through [`post_control`].
pub fn post(port: i64, graph: Graph) {
    let owner = {
        let r = rec().lock().unwrap_or_else(|e| e.into_inner());
        match r.get(&port) {
            Some(Owner::Isolate(f)) => Some(Owner::Isolate(f.clone())),
            Some(Owner::Control(f)) => Some(Owner::Control(f.clone())),
            Some(Owner::Native(s)) => Some(Owner::Native(s.clone())),
            None => None,
        }
    };
    match owner {
        Some(Owner::Isolate(f) | Owner::Control(f)) => {
            post_to_queue(&f, port, graph);
        }
        Some(Owner::Native(s)) => s(port, graph),
        None => {}
    }
}

/// Publishes with the reference already obtained from the registry; the mutex linearizes closing.
fn post_to_queue(f: &IsolateQueue, port: i64, graph: Graph) {
    let waiting = post_message(f, port, graph);
    if let Some(waiting) = waiting {
        f.notify_posted(waiting);
    }
}

/// Queues the message; whether the receiver waits (`None` when closed). The
/// wake-up happens after the mutex is released: the receiver's event loop
/// takes the same mutex between its events.
fn post_message(f: &IsolateQueue, port: i64, graph: Graph) -> Option<bool> {
    let mut m = f.messages.lock().unwrap_or_else(|e| e.into_inner());
    if m.closed {
        return None;
    }
    // Retaining neither collects nor calls Dart; closing uses this same mutex.
    let mut owners = Vec::new();
    graph.visit_values(|v| {
        if let GValue::Same(h) = *v {
            assert_eq!(f.id, isolate_id(), "shared owner outside its isolate");
            assert_eq!(graph.origin, f.id, "wrong origin of the shared owner");
            owners.push(HEAP.with(|heap| heap.borrow_mut().retain_message_owner(h)));
        }
    });
    m.normal.push_back(Message {
        port,
        graph,
        owners,
        arrival: crate::clock::Instant::now(),
    });
    Some(m.waiting)
}

/// Posts `graph` to the control queue of the isolate that owns `port` (the
/// OOB messages: `Isolate_sendOOB` holds for any port of the isolate).
fn post_control(port: i64, graph: Graph) {
    let queue = {
        let r = rec().lock().unwrap_or_else(|e| e.into_inner());
        match r.get(&port) {
            Some(Owner::Isolate(f) | Owner::Control(f)) => Some(f.clone()),
            _ => None,
        }
    };
    if let Some(f) = queue {
        {
            let mut m = f.messages.lock().unwrap_or_else(|e| e.into_inner());
            if m.closed {
                return;
            }
            m.control.push_back(graph);
        }
        let target = f.interrupt.lock().unwrap_or_else(|e| e.into_inner());
        if *target != 0 {
            // SAFETY: the context of the isolate's thread, alive while the
            // address has not been zeroed (with this mutex) by its guard.
            unsafe { request_interrupt(*target as *const crate::heap::Context) };
        }
        drop(target);
        f.notify();
    }
}

/// Clears this isolate's interrupt request (whoever serves it will drain the
/// control queue next; a message arriving later sets it again).
fn clear_interrupt_request() {
    crate::heap::CONTEXT.with(|c| {
        c.interrupt.store(0, std::sync::atomic::Ordering::SeqCst);
        set_stack_limit(c, c.stack_floor.get());
    });
}

// ---------------------------------------------------------------------------
// The main isolate's safepoint (the JIT reload).
//
// Publishing a new generation (swapping the cells of the stable
// entries, registering the tables) can only happen when no Dart frame
// of the isolate is on the stack: between two loop events — the point at which
// the VM also commits a reload (`isolate_reload.cc`). The watcher of
// `dartforge reload` compiles on its own thread and hands over the publication as
// a request in the main isolate's queue; the loop serves it before the next
// event, and an idle isolate (a server waiting for a connection) wakes up for it.

fn main_isolate() -> &'static std::sync::Mutex<Option<std::sync::Arc<IsolateQueue>>> {
    static P: std::sync::OnceLock<std::sync::Mutex<Option<std::sync::Arc<IsolateQueue>>>> =
        std::sync::OnceLock::new();
    P.get_or_init(Default::default)
}

/// This isolate is the main one: it starts accepting requests at the safepoint.
pub fn mark_main_isolate() {
    let queue = QUEUE.with(|f| f.clone());
    *main_isolate().lock().unwrap_or_else(|e| e.into_inner()) = Some(queue);
}

/// The main isolate ended: pending requests are discarded (the
/// requester receives `0`) and new ones refused.
pub fn unmark_main_isolate() {
    remove_live_isolate();
    let Some(queue) = main_isolate()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take()
    else {
        return;
    };
    let pending_list = std::mem::take(
        &mut queue
            .messages
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .safepoints,
    );
    for (f, datum) in pending_list {
        f(datum, 0);
    }
}

/// Asks for `f(datum, 1)` to run at the next safepoint of the main isolate,
/// on its thread. Returns `0` (and does not call `f`) if there is no main isolate
/// running the event loop; `1` if the request was accepted — then `f` is
/// called exactly once, with `1` at the safepoint or with `0` if the
/// isolate ends first.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_request_at_safepoint(
    f: extern "C" fn(usize, i32),
    datum: usize,
) -> i32 {
    // The registry stays locked during the insertion: the isolate's end-of-life
    // discard does not lose a request arriving at the same time.
    let main_queue = main_isolate().lock().unwrap_or_else(|e| e.into_inner());
    let Some(queue) = main_queue.as_ref() else {
        return 0;
    };
    queue
        .messages
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .safepoints
        .push_back((f, datum));
    queue.notify();
    1
}

// Stopping all isolates (the publication of a reload): the new code
// can only come in with no Dart frame on the stack of ANY isolate,
// because the cells of the stable entries belong to the process. The main
// isolate, at its safepoint, asks the others to stop at their next
// safepoint (`dartforge_stop_isolates`), swaps the code, and
// releases them (`dartforge_release_isolates`); each one redoes its own registrations
// of the new generation (the runtime state is per isolate) before continuing.

/// The isolates that a publication stops: those that run code of the program, which serve
/// requests in the event loop.
struct LiveIsolates {
    /// Each one with its debug name.
    queues: Vec<(std::sync::Arc<IsolateQueue>, String)>,
    /// Between [`dartforge_stop_isolates`] and [`dartforge_release_isolates`].
    publishing: bool,
}

static LIVE_ISOLATES: std::sync::Mutex<LiveIsolates> = std::sync::Mutex::new(LiveIsolates {
    queues: Vec::new(),
    publishing: false,
});

/// Signals the end of a publication.
static PUBLISHED: std::sync::Condvar = std::sync::Condvar::new();

/// How many isolates did not take yet the registrations of a publication: one that computes
/// may have frames of the previous code until it does ([`dartforge_isolates_to_confirm`]).
static TO_CONFIRM: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

fn live_isolates() -> std::sync::MutexGuard<'static, LiveIsolates> {
    LIVE_ISOLATES.lock().unwrap_or_else(|e| e.into_inner())
}

thread_local! {
    static LIVE_REGISTERED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// This isolate, `name`, starts: from now on a publication waits for it to reach the event loop, and
/// stops it there. One that is in progress ends first: the heap, the tables and the code of
/// this isolate are all of before it or all of after it.
fn register_live_isolate(name: &str) {
    if LIVE_REGISTERED.with(|r| r.replace(true)) {
        return;
    }
    let queue = QUEUE.with(|f| f.clone());
    let mut live = live_isolates();
    while live.publishing {
        live = PUBLISHED.wait(live).unwrap_or_else(|e| e.into_inner());
    }
    live.queues.push((queue, name.to_string()));
}

/// This isolate ended: it leaves the registry, and its pending requests are
/// answered with `0` (under the same latch: no request arrives afterwards).
fn remove_live_isolate() {
    QUEUE.with(|q| native_pump_detach(q));
    if !LIVE_REGISTERED.with(|r| r.replace(false)) {
        return;
    }
    let mine = isolate_id();
    let pending_list = {
        let mut live = live_isolates();
        live.queues.retain(|(f, _)| f.id != mine);
        QUEUE.with(|f| {
            std::mem::take(
                &mut f
                    .messages
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .safepoints,
            )
        })
    };
    for (f, datum) in pending_list {
        f(datum, 0);
    }
}

/// The barrier of a stop: how many stopped, and the registrations of the new generation
/// when the main isolate releases.
#[derive(Default)]
struct WriteBarrier {
    state: std::sync::Mutex<(usize, Option<[usize; 4]>)>,
    sig_num: std::sync::Condvar,
}

/// The stop request, in an isolate that is not the main one.
extern "C" fn stop_this_isolate(datum: usize, execute_fn: i32) {
    /// On every way out: this isolate has nothing of the previous code anymore.
    struct Confirmed;
    impl Drop for Confirmed {
        fn drop(&mut self) {
            TO_CONFIRM.fetch_sub(1, std::sync::atomic::Ordering::Release);
        }
    }
    let _confirmed = Confirmed;
    // SAFETY: `datum` is an `Arc<Barreira>` handed over by `dartforge_stop_isolates`
    // (one reference per request, returned here).
    let barrier = unsafe { std::sync::Arc::from_raw(datum as *const WriteBarrier) };
    let mut state = barrier.state.lock().unwrap_or_else(|e| e.into_inner());
    state.0 += 1;
    barrier.sig_num.notify_all();
    if execute_fn == 0 {
        return;
    }
    while state.1.is_none() {
        state = barrier
            .sig_num
            .wait(state)
            .unwrap_or_else(|e| e.into_inner());
    }
    let [area, register, rti, constants] = state.1.expect("liberado");
    drop(state);
    let as_fn = |p: usize| {
        // SAFETY: 0 or a `void ()` trampoline of the published generation.
        (p != 0).then(|| unsafe { std::mem::transmute::<usize, extern "C" fn()>(p) })
    };
    dartforge_publish_generation(as_fn(area), as_fn(register), as_fn(rti), as_fn(constants));
}

/// Stops all live isolates other than this one at their safepoint and returns the
/// stop, which [`dartforge_release_isolates`] ends. Called at the
/// main isolate's safepoint, or by a thread that is no isolate.
///
/// With `patience`, in milliseconds, it does not wait longer than that for the isolates that
/// compute: each of them takes the registrations of the new generation when it reaches its
/// safepoint ([`dartforge_isolates_to_confirm`]). Negative: it waits for all of them.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_stop_isolates(patience: i64) -> usize {
    let mine = LIVE_REGISTERED.with(|r| r.get()).then(isolate_id);
    let end = u64::try_from(patience)
        .ok()
        .map(|patience| crate::clock::Instant::now() + std::time::Duration::from_millis(patience));
    let barrier = std::sync::Arc::new(WriteBarrier::default());
    let mut n = 0;
    {
        let mut live = live_isolates();
        live.publishing = true;
        let others = live.queues.iter().map(|(f, _)| f);
        for f in others.filter(|f| Some(f.id) != mine) {
            TO_CONFIRM.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let datum = std::sync::Arc::into_raw(barrier.clone()) as usize;
            f.messages
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .safepoints
                .push_back((stop_this_isolate, datum));
            f.notify();
            n += 1;
        }
    }
    let mut state = barrier.state.lock().unwrap_or_else(|e| e.into_inner());
    while state.0 < n {
        let Some(end) = end else {
            state = barrier
                .sig_num
                .wait(state)
                .unwrap_or_else(|e| e.into_inner());
            continue;
        };
        let left = end.saturating_duration_since(crate::clock::Instant::now());
        if left.is_zero() {
            break;
        }
        state = barrier
            .sig_num
            .wait_timeout(state, left)
            .unwrap_or_else(|e| e.into_inner())
            .0;
    }
    drop(state);
    std::sync::Arc::into_raw(barrier) as usize
}

/// How many isolates still have to take the registrations of a publication that did not wait
/// for them: while it is not 0, the code of the previous generations stays in memory.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_isolates_to_confirm() -> i64 {
    TO_CONFIRM.load(std::sync::atomic::Ordering::Acquire)
}

/// The debug names of the isolates that did not reach yet the safepoint that a publication
/// asked for, with `, ` between them. Returns how many bytes it wrote.
///
/// # Safety
/// `text` points to `capacity` writable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dartforge_awaited_isolates(text: *mut u8, capacity: i64) -> i64 {
    let asked = |f: &IsolateQueue| {
        let messages = f.messages.lock().unwrap_or_else(|e| e.into_inner());
        !messages.safepoints.is_empty()
    };
    let main = main_isolate()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .filter(|f| asked(f));
    // The main one is among the others only after its `main` returned.
    let mut names: Vec<String> = live_isolates()
        .queues
        .iter()
        .filter(|(f, _)| asked(f) && main.as_ref().is_none_or(|m| m.id != f.id))
        .map(|(_, name)| name.clone())
        .collect();
    if main.is_some() {
        names.insert(0, "main".to_string());
    }
    let names = names.join(", ");
    let n = names.len().min(usize::try_from(capacity).unwrap_or(0));
    // SAFETY: `n` is at most the capacity of the buffer.
    unsafe { std::ptr::copy_nonoverlapping(names.as_ptr(), text, n) };
    n as i64
}

/// Releases the isolates of the stop `stopped_flag`: each one redoes the registrations of the
/// new generation (`area`, `register`, `rti`, `constants`, `void ()` trampolines or 0) on
/// its thread and continues.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_release_isolates(
    stopped_flag: usize,
    area: usize,
    register: usize,
    rti: usize,
    constants: usize,
) {
    // SAFETY: `stopped_flag` came from `dartforge_stop_isolates`, once.
    let barrier = unsafe { std::sync::Arc::from_raw(stopped_flag as *const WriteBarrier) };
    barrier.state.lock().unwrap_or_else(|e| e.into_inner()).1 =
        Some([area, register, rti, constants]);
    barrier.sig_num.notify_all();
    live_isolates().publishing = false;
    PUBLISHED.notify_all();
}

/// Whether something other than events waits for the loop: a request at the
/// safepoint, a control message or the interrupt request of one.
fn has_requests() -> bool {
    // A WebAssembly module has a single isolate and no ports.
    if cfg!(target_arch = "wasm32") {
        return false;
    }
    dartforge_pending_interrupt() != 0
        || QUEUE.with(|f| {
            let m = f.messages.lock().unwrap_or_else(|e| e.into_inner());
            !m.safepoints.is_empty() || !m.control.is_empty()
        })
}

/// Serves the requests at this isolate's safepoint (the event loop).
fn serve_safepoints() {
    // A WebAssembly module has a single isolate and no ports (`dart:isolate`
    // throws `UnsupportedError`, as in dart2wasm): nothing to serve.
    if cfg!(target_arch = "wasm32") {
        return;
    }
    loop {
        let request = QUEUE.with(|f| {
            f.messages
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .safepoints
                .pop_front()
        });
        let Some((f, datum)) = request else { return };
        f(datum, 1);
    }
}

/// The next message of this isolate's control port.
fn next_control() -> Option<Graph> {
    clear_interrupt_request();
    QUEUE.with(|f| {
        f.messages
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .control
            .pop_front()
    })
}

/// Opens this isolate's control port and returns the id.
fn open_control_port() -> i64 {
    let id = next_port_id();
    let queue = QUEUE.with(|f| f.clone());
    rec()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(id, Owner::Control(queue));
    id
}

/// Closes all ports of this isolate (it ended): messages that
/// arrive afterwards are discarded, as in the VM.
fn close_isolate_ports() {
    let mine = isolate_id();
    rec()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .retain(|_, d| match d {
            Owner::Isolate(f) | Owner::Control(f) => f.id != mine,
            Owner::Native(_) => true,
        });
    OPEN_PORTS.with(|p| p.borrow_mut().clear());
    let pending_list = QUEUE.with(|f| {
        let mut m = f.messages.lock().unwrap_or_else(|e| e.into_inner());
        m.closed = true;
        m.control.clear();
        std::mem::take(&mut m.normal)
    });
    for m in pending_list {
        release_message_owners(&m.owners);
    }
}

/// Closes a native port: the following messages are discarded.
pub fn close_native_port(id: i64) {
    rec().lock().unwrap_or_else(|e| e.into_inner()).remove(&id);
}

/// Opens a native port served by `service` and returns the id.
pub fn open_native_port(service: NativeService) -> i64 {
    let id = next_port_id();
    rec()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(id, Owner::Native(service));
    id
}

thread_local! {
    /// `NativeCallable.isolateLocal` opened with `keepIsolateAlive`
    /// (`ffi_callbacks.rs`): each one keeps the isolate alive like a port.
    static CALLBACKS_KEEPING_ALIVE: std::cell::Cell<i64> = const { std::cell::Cell::new(0) };
}

/// Adds `delta` to the local callbacks that keep the isolate alive.
pub fn adjust_callbacks_keeping_alive(delta: i64) {
    CALLBACKS_KEEPING_ALIVE.with(|c| c.set((c.get() + delta).max(0)));
}

/// Whether the isolate has an open port (or local callback) that keeps it alive.
fn has_live_port() -> bool {
    native_pump_current().is_some()
        || CALLBACKS_KEEPING_ALIVE.with(|c| c.get() > 0)
        || OPEN_PORTS.with(|p| p.borrow().values().any(|&v| v))
}

/// The arrival of the oldest message in the queue, if any.
fn next_arrival() -> Option<crate::clock::Instant> {
    // A WebAssembly module has a single isolate and no ports (`dart:isolate`
    // throws `UnsupportedError`, as in dart2wasm): nothing to serve.
    if cfg!(target_arch = "wasm32") {
        return None;
    }
    QUEUE.with(|f| {
        f.messages
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .normal
            .front()
            .map(|m| m.arrival)
    })
}

/// Waits for a message until `deadline` (or without deadline). Returns whether one arrived. With
/// `control_only` (the isolate paused), only a control message wakes it.
fn wait_message(deadline: Option<crate::clock::Instant>, control_only: bool) -> bool {
    QUEUE.with(|f| {
        let mut m = f.messages.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if !m.control.is_empty()
                || !m.safepoints.is_empty()
                || (!control_only && !m.normal.is_empty())
            {
                m.waiting = false;
                return true;
            }
            if !control_only {
                let pump = f.native_pump.owner_clone();
                if let Some(pump) = pump {
                    m.waiting = false;
                    drop(m);
                    pump.run(deadline, false);
                    // Native callbacks may change timers or keepalive without
                    // posting a message. Recompute everything in the outer loop.
                    return false;
                }
            }
            // From here until it returns, a sender must wake this thread
            // (`IsolateQueue::notify_posted`).
            m.waiting = true;
            match deadline {
                None => m = f.sig_num.wait(m).unwrap_or_else(|e| e.into_inner()),
                Some(p) => {
                    let current_time = crate::clock::Instant::now();
                    if current_time >= p {
                        m.waiting = false;
                        return false;
                    }
                    if Waker::ACTIVE {
                        // The timed `kevent` (see [`Waker`]): a notification
                        // arriving between releasing the mutex and waiting stays
                        // pending in the `EVFILT_USER` and wakes immediately.
                        drop(m);
                        f.waker.wait_for(p - current_time);
                        m = f.messages.lock().unwrap_or_else(|e| e.into_inner());
                    } else {
                        m = f
                            .sig_num
                            .wait_timeout(m, p - current_time)
                            .unwrap_or_else(|e| e.into_inner())
                            .0;
                    }
                }
            }
        }
    })
}

/// Releases tokens exclusively in the heap that created them (the receiver).
fn release_message_owners(owners: &[u64]) {
    HEAP.with(|h| {
        let mut h = h.borrow_mut();
        for &id in owners {
            h.release_message_owner(id);
        }
    });
}

/// Takes the next message, materializes it and dispatches it through the generated
/// code's `call`. `None` without a message; otherwise, whether somebody heard it.
///
/// As in the VM (`IsolateMessageHandler::HandleMessage`), the message is read before the
/// search for who hears it, and reading a map may call the `hashCode` of its keys: that
/// happens also for a port that closed meanwhile and for a control port, which are not
/// in `OPEN_PORTS`. Nobody hears a message that threw while it was read, or whose port
/// has no handler: the Dart dispatcher then does not ask for it.
fn dispatch_next(call: extern "C" fn(i64) -> i64) -> Option<bool> {
    let m = QUEUE.with(|f| {
        f.messages
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .normal
            .pop_front()
    })?;
    let open = || OPEN_PORTS.with(|p| p.borrow().contains_key(&m.port));
    // Only the copy of an object can run code of the program ([`redo_copied_indices`]),
    // and not that of these, which most messages have.
    let inert = |cid: i32| {
        use crate::layout::cid::{CAPABILITY, GROWABLE_LIST, SEND_PORT};
        matches!(cid, CAPABILITY | GROWABLE_LIST | SEND_PORT)
    };
    if !open()
        && !(m.graph.nodes.iter())
            .any(|(n, _)| matches!(n, GNode::Instance { cid, .. } if !inert(*cid)))
    {
        release_message_owners(&m.owners);
        return Some(false);
    }
    let value = materialize(&m.graph);
    HEAP.with(|h| h.borrow_mut().set_global_root(MESSAGE_ROOT, value));
    release_message_owners(&m.owners);
    let dispatcher = DISPATCHER.with(|d| *d.borrow());
    let mut heard = false;
    if dispatcher != 0 && dartforge_exception_pending() == 0 && open() {
        CURRENT.with(|a| *a.borrow_mut() = (m.port, value));
        dart_r1(call as usize, dispatcher);
        heard = CURRENT.with(|a| a.replace((0, 0))).0 == 0;
    }
    HEAP.with(|h| h.borrow_mut().set_global_root(MESSAGE_ROOT, 0));
    Some(heard)
}

// ---------------------------------------------------------------------------
// Overlay natives (`native_sdk/isolate/isolate_patch.dart`).

/// `DartForge_port_open(port)`: opens a port of this isolate for the
/// object `port` (a `_RawReceivePort`) and returns the id.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_port_open(_object: i64) -> i64 {
    let id = next_port_id();
    let queue = QUEUE.with(|f| f.clone());
    rec()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(id, Owner::Isolate(queue));
    OPEN_PORTS.with(|p| p.borrow_mut().insert(id, true));
    id
}

/// `DartForge_port_close(id)`: closes the port; pending messages for
/// it are discarded at dispatch ([`dispatch_next`]).
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_port_close(id: i64) {
    rec().lock().unwrap_or_else(|e| e.into_inner()).remove(&id);
    OPEN_PORTS.with(|p| p.borrow_mut().remove(&id));
}

/// `DartForge_port_set_keep_alive(id, keep)`: `keepIsolateAlive`.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_port_set_keep_alive(id: i64, keep: u8) {
    OPEN_PORTS.with(|p| {
        if let Some(v) = p.borrow_mut().get_mut(&id) {
            *v = keep != 0;
        }
    });
}

/// `DartForge_port_keeps_alive(id)`.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_port_keeps_alive(id: i64) -> u8 {
    OPEN_PORTS.with(|p| u8::from(p.borrow().get(&id).copied().unwrap_or(false)))
}

/// `DartForge_port_send(id, message)`: copies and posts. Returns 1 if the
/// message has an unsendable object (the description stays in
/// `DartForge_port_refusal`); a native port is of no isolate group, and what does not go
/// there throws here.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_port_send(id: i64, message: i64) -> u8 {
    let carry = {
        let r = rec().lock().unwrap_or_else(|e| e.into_inner());
        let queue = QUEUE.with(|f| f.id);
        match r.get(&id) {
            Some(Owner::Isolate(f)) if f.id == queue => Carry::Share,
            Some(Owner::Native(_)) => Carry::Native,
            _ => Carry::Copy,
        }
    };
    if carry == Carry::Native && refused_outside_the_group(message) {
        return 0;
    }
    match copy_to_graph(message, carry) {
        Ok(g) => {
            post(id, g);
            0
        }
        Err(IllegalMessage { text: d, .. }) => {
            LAST_REJECTION.with(|u| *u.borrow_mut() = d);
            1
        }
    }
}

/// `DartForge_port_refusal()`: why the last message was refused.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_port_refusal() -> i64 {
    let d = LAST_REJECTION.with(|u| u.borrow().clone());
    HEAP.with(|h| h.borrow_mut().allocate_str(&d))
}

/// `DartForge_ports_dispatcher(f)`: the argument-less closure the loop
/// calls for each message (`_RawReceivePort._dispatch`).
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_ports_dispatcher(f: i64) {
    HEAP.with(|h| h.borrow_mut().set_global_root(DISPATCHER_ROOT, f));
    DISPATCHER.with(|d| *d.borrow_mut() = f);
}

/// `DartForge_port_current()`: the port of the message being dispatched, until somebody
/// asks for the message.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_port_current() -> i64 {
    CURRENT.with(|a| a.borrow().0)
}

/// `DartForge_current_message()`: the message being dispatched.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_current_message() -> i64 {
    CURRENT.with(|a| {
        let mut a = a.borrow_mut();
        a.0 = 0;
        a.1
    })
}

/// `DartForge_class_transferable(object)`: the class of `object` has its
/// first field moved in a message (`TransferableTypedData`).
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_class_transferable(object: i64) {
    let class = HEAP.with(|h| h.borrow().object(object).map(|o| o.class_id));
    if let Some(c) = class
        && !transferable_classes().contains(&c)
    {
        transferable()
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .insert(c);
    }
}

/// `DartForge_capability_new()`: a capability id unique in the process.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_capability_new() -> i64 {
    static NEXT_ID: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(1);
    NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// The registered name of class `c` (empty if none).
fn class_name(c: i64) -> String {
    CLASS_NAMES
        .with(|m| m.borrow().get(&c).cloned())
        .unwrap_or_default()
}
