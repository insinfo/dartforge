//! Partial escape analysis: an object that escapes on one branch only is created on
//! that branch (Stadler et al., CGO 2014; the VM's `DelayAllocations` and
//! `AllocationSinking` move it for the same reason).
//!
//! `escape` replaces the objects that nobody sees. Here one place sees the object: the
//! **publication**, the first use that is not a read or a write of a field. The
//! allocation and the writes of its fields move to the point right before it, and
//! every access that runs before becomes the access of a local, as in `escape`.
//!
//! # Why the program cannot tell
//!
//! - **Effects and exceptions stay in place.** Only the allocation and the writes to
//!   the fields of the new object move, and neither throws nor is observed: until the
//!   publication no other code has a reference to the object. The operands (the
//!   arguments of the constructor, its checks and its calls) stay where they were,
//!   and a local keeps each value until the write.
//! - **One instance.** The publication dominates every other use that needs the object,
//!   and runs at most once for each time the allocation ran, so all the names of the
//!   object give the same reference: `identical`, `hashCode` and `Expando` see one.
//! - **What is read without the object is what the object has.** A read that some path
//!   reaches from the publication, but that also runs without it, uses the local. It is
//!   accepted only for a `final`, not `late` field that nobody writes from the
//!   publication on: no code can have changed it.
//! - **The collector.** At the publication the object is allocated and filled with no
//!   collection point between; its references are values of the function, which the
//!   roots already follow.
//!
//! # What it refuses
//!
//! A publication in the block of the allocation (nothing to win), in a `phi`, by the
//! capture of a closure, in a native call or by the identity of the object; a call whose
//! target is not known, or that creates a weak reference or a finalizer; escapes
//! on two branches; a loop between the allocation and a use; a handler of a `try`
//! in that stretch; a write to a field from the publication on (a constructor that
//! publishes `this`); a field of mixed representations.

use super::cfg::Cfg;
use super::effects;
use super::escape::{access, allocated_class, const_index, flag};
use super::operands::{
    default_constant, function_types, largest_ids, operand_type, operands, terminator_operands,
};
use crate::hir::*;
use std::collections::{BTreeMap, HashMap, HashSet};

/// How many objects of one function move at most: a bound on the compile time.
const MOST: usize = 32;

/// A point of the function: the block and the instruction before which it is
/// (`instructions.len()`: the terminator).
type Point = (usize, usize);

/// What a function does with one object.
struct Uses {
    /// The accesses to its fields: the point, the field, and whether it writes.
    accesses: Vec<(Point, usize, bool)>,
    /// The uses that need the object, in the order of the blocks.
    escapes: Vec<Point>,
    /// The type of the local of each field.
    fields: BTreeMap<usize, Type>,
}

/// Where the object moves.
struct Move {
    object: ValueId,
    allocation: Point,
    publication: Point,
    /// The accesses that use the locals.
    before: Vec<Point>,
    fields: BTreeMap<usize, Type>,
}

/// Moves the objects of `func` that one branch publishes. `report` receives each
/// decision. Returns whether anything changed; the locals are left for `mem2reg`.
pub(super) fn move_one(
    func: &mut Function,
    do_not_throw: &HashSet<String>,
    report: &mut dyn FnMut(ValueId, &str),
) -> bool {
    let mut allocations = Vec::new();
    for (bi, b) in func.blocks.iter().enumerate() {
        for (i, (v, inst, _)) in b.instructions.iter().enumerate() {
            if allocated_class(inst).is_some() {
                allocations.push((*v, (bi, i)));
            }
        }
    }
    if allocations.is_empty() {
        return false;
    }
    let cfg = Cfg::new(func);
    let types = function_types(func);
    for (object, allocation) in allocations {
        if !cfg.reachable(allocation.0) {
            continue;
        }
        match plan(func, &cfg, &types, do_not_throw, object, allocation) {
            Ok(planned) => {
                report(object, "moved");
                apply(func, planned);
                return true;
            }
            Err(why) => report(object, why),
        }
    }
    false
}

/// Moves up to [`MOST`] objects of `func`, promoting the locals after each one: the
/// object stored in another that has just moved may move too.
pub(super) fn move_objects(
    func: &mut Function,
    do_not_throw: &HashSet<String>,
    report: &mut dyn FnMut(ValueId, &str),
) -> bool {
    let mut moved = 0;
    while moved < MOST && move_one(func, do_not_throw, report) {
        super::mem2reg::promote(func);
        moved += 1;
    }
    moved > 0
}

/// The uses of `object`, or why one of them stops the move.
fn uses(
    func: &Function,
    types: &HashMap<ValueId, Type>,
    object: ValueId,
) -> Result<Uses, &'static str> {
    let mut found = Uses {
        accesses: Vec::new(),
        escapes: Vec::new(),
        fields: BTreeMap::new(),
    };
    let is = |o: &Operand| *o == Operand::Val(object);
    for (bi, b) in func.blocks.iter().enumerate() {
        for (i, (_, inst, ty)) in b.instructions.iter().enumerate() {
            let mut count = 0;
            operands(inst, &mut |o| count += usize::from(is(o)));
            if count == 0 {
                continue;
            }
            if matches!(inst, Instruction::Phi { .. }) {
                return Err("phi");
            }
            if access(inst) != Some(object) || count > 1 {
                found.escapes.push((bi, i));
                continue;
            }
            let (field, written) = field_access(inst, types).ok_or("unknown field")?;
            let ty = written.unwrap_or(*ty);
            if !matches!(ty, Type::Ref | Type::I64 | Type::F64 | Type::I1 | Type::I8)
                || *found.fields.entry(field).or_insert(ty) != ty
            {
                return Err("mixed representations");
            }
            found.accesses.push(((bi, i), field, written.is_some()));
        }
        let mut escapes = false;
        terminator_operands(&b.terminator, &mut |o| escapes |= is(o));
        if escapes {
            found.escapes.push((bi, b.instructions.len()));
        }
    }
    Ok(found)
}

/// The field of a recognized access and the type of the value it writes.
fn field_access(
    inst: &Instruction,
    types: &HashMap<ValueId, Type>,
) -> Option<(usize, Option<Type>)> {
    match inst {
        Instruction::CallRuntime { args, .. } | Instruction::DeclaredFieldCall { args, .. } => {
            let field = const_index(&args[1].0)?;
            if args.len() == 2 {
                return Some((field, None));
            }
            let ty = operand_type(&args[2].0, types)?;
            // The tag of the write says the same as the representation.
            (flag(&args[3].0)? == (ty == Type::Ref)).then_some((field, Some(ty)))
        }
        Instruction::GetField { index, .. } => Some((*index, None)),
        Instruction::SetField { index, value, .. } => {
            Some((*index, Some(operand_type(value, types)?)))
        }
        _ => None,
    }
}

/// Decides whether `object` moves, and where.
fn plan(
    func: &Function,
    cfg: &Cfg,
    types: &HashMap<ValueId, Type>,
    do_not_throw: &HashSet<String>,
    object: ValueId,
    allocation: Point,
) -> Result<Move, &'static str> {
    let Uses {
        accesses,
        mut escapes,
        fields,
    } = uses(func, types, object)?;
    escapes.retain(|p| cfg.reachable(p.0));
    if escapes.is_empty() {
        return Err("no publication");
    }
    // One publication, which dominates the other uses that need the object.
    let publication = (escapes.iter().copied())
        .find(|p| escapes.iter().all(|q| dominates(cfg, *p, *q)))
        .ok_or("two branches")?;
    let (home, place) = (allocation.0, publication.0);
    if place == home {
        return Err("published at once");
    }
    publishes(func, publication, object)?;
    if pending(func, publication, do_not_throw) {
        return Err("exception to check");
    }

    // The blocks that run after the allocation, until the function ends or allocates
    // again, and those of them after the publication.
    let after = reached(cfg, home, home);
    let published = reached(cfg, place, home);
    if !escapes_without(func, cfg, home, place) {
        return Err("always published");
    }
    // The uses after the publication have the object: only the others need a stretch
    // without loops and handlers.
    let used: HashSet<usize> = (accesses.iter().map(|(p, _, _)| *p))
        .filter(|p| !dominates(cfg, publication, *p))
        .map(|p| p.0)
        .chain([place])
        .collect();
    let stretch = leading_to(cfg, &after, &used, home);
    if has_cycle(cfg, &stretch, home) {
        return Err("loop");
    }
    let handles = |b: usize| {
        (func.blocks[b].instructions.iter()).any(|(_, inst, _)| {
            matches!(inst, Instruction::CallRuntime { name, .. } if name == "dartforge_exception_clear")
        })
    };
    if stretch.iter().any(|&b| handles(b)) {
        return Err("try");
    }

    let mut before = Vec::new();
    for (point, _, writes) in accesses {
        if !cfg.reachable(point.0) {
            return Err("dead access");
        }
        let has_object = dominates(cfg, publication, point);
        let may_be_published = has_object || published.contains(&point.0);
        if writes && may_be_published {
            return Err("written after the publication");
        }
        if has_object {
            continue;
        }
        if may_be_published && !unchangeable(&func.blocks[point.0].instructions[point.1].1) {
            return Err("field that may change");
        }
        before.push(point);
    }
    Ok(Move {
        object,
        allocation,
        publication,
        before,
        fields,
    })
}

/// Does every path from the entry to `q` go through `p`, before `q`?
fn dominates(cfg: &Cfg, p: Point, q: Point) -> bool {
    if p.0 == q.0 {
        return p.1 <= q.1;
    }
    let mut b = q.0;
    while cfg.idom[b] != b {
        b = cfg.idom[b];
        if b == p.0 {
            return true;
        }
    }
    false
}

/// The blocks that a path from the end of `from` reaches without going through `stop`.
fn reached(cfg: &Cfg, from: usize, stop: usize) -> HashSet<usize> {
    let mut found = HashSet::new();
    let mut work = cfg.successors[from].clone();
    while let Some(b) = work.pop() {
        if b != stop && found.insert(b) {
            work.extend(&cfg.successors[b]);
        }
    }
    found
}

/// The block to which `b` goes when an exception is pending.
fn on_exception(func: &Function, b: usize) -> Option<BlockId> {
    let Terminator::CondBranch {
        cond: Operand::Val(cond),
        then_block,
        ..
    } = &func.blocks[b].terminator
    else {
        return None;
    };
    (func.blocks[b].instructions.iter())
        .any(|(v, inst, _)| v == cond && effects::is_check(inst))
        .then_some(*then_block)
}

/// Can the function end, or allocate again, without the publication and without an
/// exception? A path that ends in an exception alone wins nothing.
fn escapes_without(func: &Function, cfg: &Cfg, home: usize, place: usize) -> bool {
    let mut seen = HashSet::from([place]);
    let mut work = vec![home];
    while let Some(b) = work.pop() {
        let thrown = on_exception(func, b);
        for &s in &cfg.successors[b] {
            if s == home {
                return true;
            }
            if thrown != Some(func.blocks[s].id) && seen.insert(s) {
                work.push(s);
            }
        }
        if matches!(func.blocks[b].terminator, Terminator::Return(_)) {
            return true;
        }
    }
    false
}

/// The blocks of `after` from which a path leads to one of `used`.
fn leading_to(
    cfg: &Cfg,
    after: &HashSet<usize>,
    used: &HashSet<usize>,
    home: usize,
) -> HashSet<usize> {
    let mut found = HashSet::new();
    let mut work: Vec<usize> = used.iter().copied().filter(|&b| b != home).collect();
    while let Some(b) = work.pop() {
        if after.contains(&b) && found.insert(b) {
            work.extend(cfg.predecessors[b].iter().filter(|&&p| p != home));
        }
    }
    found
}

/// Is there a loop in `blocks` that does not go through `home`?
fn has_cycle(cfg: &Cfg, blocks: &HashSet<usize>, home: usize) -> bool {
    let inside = |b: &usize| *b != home && blocks.contains(b);
    let mut entries: HashMap<usize, usize> = (blocks.iter())
        .map(|&b| (b, cfg.predecessors[b].iter().filter(|p| inside(p)).count()))
        .collect();
    let mut work: Vec<usize> = (entries.iter())
        .filter(|(_, n)| **n == 0)
        .map(|(b, _)| *b)
        .collect();
    let mut removed = 0;
    while let Some(b) = work.pop() {
        removed += 1;
        for s in cfg.successors[b].iter().filter(|s| inside(s)) {
            let n = entries.get_mut(s).expect("a block of the stretch");
            *n -= 1;
            if *n == 0 {
                work.push(*s);
            }
        }
    }
    removed != blocks.len()
}

/// Accepts the publications of the first version: a global, a field, an element, the
/// return, a `throw`, and a call of a known function.
fn publishes(func: &Function, (b, i): Point, object: ValueId) -> Result<(), &'static str> {
    let Some((_, inst, _)) = func.blocks[b].instructions.get(i) else {
        return Ok(());
    };
    let first = |args: &[(Operand, Type)]| matches!(args.first(), Some((Operand::Val(v), _)) if *v == object);
    match inst {
        Instruction::StoreGlobal { .. } | Instruction::SetListElement { .. } => Ok(()),
        Instruction::SetField { object: o, .. } if *o != Operand::Val(object) => Ok(()),
        Instruction::CallStatic { symbol, .. } => {
            let weak = ["WeakReference", "Finalizer", "Expando", "_WeakProperty"];
            if weak.iter().any(|name| symbol.contains(name)) {
                Err("weak reference or finalizer")
            } else {
                Ok(())
            }
        }
        Instruction::CallRuntime { name, args, .. }
        | Instruction::DeclaredFieldCall { name, args, .. } => match name.as_str() {
            "dartforge_object_set" if !first(args) => Ok(()),
            "dartforge_exception_throw" => Ok(()),
            _ => Err("runtime call"),
        },
        Instruction::ICmp(..) => Err("identity"),
        Instruction::AllocEnv { .. }
        | Instruction::AllocCell { .. }
        | Instruction::CellSet { .. }
        | Instruction::AllocClosure { .. }
        | Instruction::AllocClosureTyped { .. } => Err("captured"),
        Instruction::NativeCall { .. } | Instruction::CompositeNativeCall { .. } => {
            Err("native call")
        }
        Instruction::CallSelector { .. }
        | Instruction::CallClosure { .. }
        | Instruction::TypedCall { .. }
        | Instruction::CallInterface { .. }
        | Instruction::CallDynamic { .. }
        | Instruction::CallSelectorForward { .. }
        | Instruction::CallClosureForward { .. } => Err("unknown target"),
        _ => Err("other use"),
    }
}

/// May an exception wait for its check at the point? The allocation would run with it.
fn pending(func: &Function, (b, i): Point, do_not_throw: &HashSet<String>) -> bool {
    for (_, inst, _) in func.blocks[b].instructions[..i].iter().rev() {
        if effects::is_check(inst) {
            return false;
        }
        if effects::instruction_throws(inst, do_not_throw) {
            return true;
        }
    }
    false
}

/// Does the read take a field that never changes after its first write?
fn unchangeable(read: &Instruction) -> bool {
    matches!(read, Instruction::DeclaredFieldCall { declaration, .. }
        if declaration.is_final && !declaration.is_late)
}

/// Moves the object: the locals, zeroed where it was allocated; the accesses before the
/// publication over them; and at the publication the allocation, with the same value
/// id, and the writes of the fields.
fn apply(func: &mut Function, planned: Move) {
    let Move {
        object,
        allocation: (home, at),
        publication: (place, point),
        before,
        fields,
    } = planned;
    let (mut next, _) = largest_ids(func);
    let mut fresh = || {
        next += 1;
        ValueId(next)
    };
    let locals: BTreeMap<usize, ValueId> = fields.keys().map(|&i| (i, fresh())).collect();
    let types = function_types(func);

    // The write of each field that some path did, to write it again.
    let mut writes: BTreeMap<usize, Instruction> = BTreeMap::new();
    for &(b, i) in &before {
        let (_, inst, ty) = &mut func.blocks[b].instructions[i];
        let (field, written) = field_access(inst, &types).expect("an access of the plan");
        let ptr = Operand::Val(locals[&field]);
        if written.is_none() {
            *inst = Instruction::Load { ptr, ty: *ty };
            continue;
        }
        let val = match inst {
            Instruction::SetField { value, .. } => value.clone(),
            Instruction::CallRuntime { args, .. } | Instruction::DeclaredFieldCall { args, .. } => {
                args[2].0.clone()
            }
            _ => unreachable!("a write of the plan"),
        };
        writes.entry(field).or_insert_with(|| inst.clone());
        *inst = Instruction::Store { ptr, val };
        *ty = Type::Void;
    }

    // At the publication. Its block is not that of the allocation.
    let creation = func.blocks[home].instructions[at].clone();
    let mut values = Vec::new();
    let mut filled = vec![creation];
    for (field, mut write) in writes {
        let (value, ty) = (fresh(), fields[&field]);
        let ptr = Operand::Val(locals[&field]);
        values.push((value, Instruction::Load { ptr, ty }, ty));
        let written = match &mut write {
            Instruction::SetField { value, .. } => value,
            Instruction::CallRuntime { args, .. } | Instruction::DeclaredFieldCall { args, .. } => {
                &mut args[2].0
            }
            _ => unreachable!("a write of the plan"),
        };
        *written = Operand::Val(value);
        filled.push((fresh(), write, Type::Void));
    }
    values.append(&mut filled);
    func.blocks[place].instructions.splice(point..point, values);

    // A new object in each turn of an outer loop starts zeroed: so do the locals.
    let zeroed = (fields.iter()).map(|(i, ty)| {
        let ptr = Operand::Val(locals[i]);
        let val = default_constant(*ty);
        (fresh(), Instruction::Store { ptr, val }, Type::Void)
    });
    let zeroed: Vec<_> = zeroed.collect();
    func.blocks[home].instructions.splice(at..=at, zeroed);
    let allocas = (fields.iter()).map(|(i, ty)| (locals[i], Instruction::Alloca(*ty), Type::Ptr));
    func.blocks[0].instructions.splice(0..0, allocas);
    debug_assert!(
        func.blocks[place]
            .instructions
            .iter()
            .any(|(v, _, _)| *v == object),
        "the object is created at the publication"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const OBJECT: ValueId = ValueId(1);

    fn val(n: u32) -> Operand {
        Operand::Val(ValueId(n))
    }

    fn int(n: i64) -> Operand {
        Operand::Constant(Constant::Int(n))
    }

    fn runtime(name: &str, args: Vec<(Operand, Type)>, ret_ty: Type) -> Instruction {
        let name = name.into();
        Instruction::CallRuntime { name, args, ret_ty }
    }

    fn declared(call: Instruction, is_final: bool) -> Instruction {
        let Instruction::CallRuntime { name, args, ret_ty } = call else {
            unreachable!()
        };
        let declaration = FieldDeclaration {
            library_uri: "file:///p.dart".into(),
            owner: "P".into(),
            name: "x".into(),
            is_final,
            is_late: false,
            layout_index: 0,
            storage_type: Type::I64,
        };
        Instruction::DeclaredFieldCall {
            declaration,
            name,
            args,
            ret_ty,
        }
    }

    fn read(is_final: bool) -> Instruction {
        let args = vec![(val(OBJECT.0), Type::Ref), (int(0), Type::I64)];
        declared(runtime("dartforge_object_get", args, Type::I64), is_final)
    }

    fn write(value: Operand) -> Instruction {
        let args = vec![
            (val(OBJECT.0), Type::Ref),
            (int(0), Type::I64),
            (value, Type::I64),
            (int(0), Type::I8),
        ];
        declared(runtime("dartforge_object_set", args, Type::Void), true)
    }

    fn publish() -> Instruction {
        Instruction::StoreGlobal {
            symbol: "g".into(),
            val: val(OBJECT.0),
            ty: Type::Ref,
            root: None,
        }
    }

    fn branch(then_block: u32, else_block: u32) -> Terminator {
        Terminator::CondBranch {
            cond: val(0),
            then_block: BlockId(then_block),
            else_block: BlockId(else_block),
        }
    }

    /// `f(bool v0, int v9) { p = P(v9); if (v0) { publish } join: return p.x; }`:
    /// block 0 allocates, 1 publishes, 2 is the other branch and 3 the join.
    fn diamond() -> Function {
        let new = vec![(int(200), Type::I64), (int(1), Type::I64)];
        let new = runtime("dartforge_object_new", new, Type::Ref);
        let block = |id, instructions, terminator| BasicBlock {
            id: BlockId(id),
            instructions,
            terminator,
        };
        Function {
            symbol: "f".into(),
            name: "f".into(),
            debug_info: None,
            params: vec![
                (ValueId(0), "c".into(), Type::I1),
                (ValueId(9), "x".into(), Type::I64),
            ],
            return_ty: Type::I64,
            blocks: vec![
                block(
                    0,
                    vec![
                        (OBJECT, new, Type::Ref),
                        (ValueId(2), write(val(9)), Type::Void),
                    ],
                    branch(1, 2),
                ),
                block(
                    1,
                    vec![(ValueId(3), publish(), Type::Void)],
                    Terminator::Branch(BlockId(3)),
                ),
                block(2, vec![], Terminator::Branch(BlockId(3))),
                block(
                    3,
                    vec![(ValueId(4), read(true), Type::I64)],
                    Terminator::Return(Some(val(4))),
                ),
            ],
        }
    }

    fn moved(f: &mut Function) -> (bool, Vec<String>) {
        let mut why = Vec::new();
        let changed = move_objects(f, &HashSet::new(), &mut |_, w| why.push(w.into()));
        (changed, why)
    }

    fn refused(f: &mut Function, reason: &str) {
        let before = format!("{f:?}");
        assert_eq!(moved(f), (false, vec![reason.to_string()]));
        assert_eq!(format!("{f:?}"), before);
    }

    #[test]
    fn the_object_is_created_on_the_branch_that_publishes_it() {
        let mut f = diamond();
        assert!(moved(&mut f).0);
        assert!(f.blocks[0].instructions.is_empty(), "{f:?}");
        let names: Vec<_> = (f.blocks[1].instructions.iter())
            .map(|(v, _, _)| *v)
            .collect();
        // The allocation keeps its id, then the write of the field, then the publication.
        assert_eq!((names.len(), names[0], names[2]), (3, OBJECT, ValueId(3)));
        assert!(matches!(&f.blocks[1].instructions[1].1,
            Instruction::DeclaredFieldCall { args, .. } if args[2].0 == val(9)));
        // The read of the `final` field after the join is the value written.
        assert!(matches!(&f.blocks[3].terminator, Terminator::Return(Some(o)) if *o == val(9)));
    }

    #[test]
    fn a_field_that_may_change_is_not_read_from_the_local() {
        let mut f = diamond();
        f.blocks[3].instructions[0].1 = read(false);
        refused(&mut f, "field that may change");
        // On the path without the publication any field may.
        let mut f = diamond();
        let read = std::mem::take(&mut f.blocks[3].instructions);
        f.blocks[2].instructions = read;
        f.blocks[2].terminator = Terminator::Return(Some(val(4)));
        f.blocks[3].terminator = Terminator::Return(Some(int(0)));
        assert!(moved(&mut f).0);
    }

    #[test]
    fn refuses_a_write_after_the_publication() {
        let mut f = diamond();
        f.blocks[1]
            .instructions
            .push((ValueId(5), write(int(3)), Type::Void));
        refused(&mut f, "written after the publication");
    }

    #[test]
    fn refuses_two_branches_and_the_block_of_the_allocation() {
        let mut f = diamond();
        f.blocks[2]
            .instructions
            .push((ValueId(5), publish(), Type::Void));
        refused(&mut f, "two branches");
        let mut f = diamond();
        f.blocks[0]
            .instructions
            .push((ValueId(5), publish(), Type::Void));
        refused(&mut f, "published at once");
    }

    #[test]
    fn refuses_a_loop_around_the_publication() {
        let mut f = diamond();
        // 1 publishes and may go to itself: one object, published many times.
        f.blocks[1].terminator = branch(1, 3);
        refused(&mut f, "loop");
        // A loop around the allocation creates a new object in each turn.
        let mut f = diamond();
        let mut entry = f.blocks[0].clone();
        entry.instructions.clear();
        entry.terminator = Terminator::Branch(BlockId(4));
        f.blocks[0].id = BlockId(4);
        f.blocks.insert(0, entry);
        f.blocks[3].terminator = Terminator::Branch(BlockId(4));
        assert!(moved(&mut f).0);
    }

    #[test]
    fn refuses_a_handler_and_a_pending_exception() {
        let clear = runtime("dartforge_exception_clear", vec![], Type::Void);
        let mut f = diamond();
        f.blocks[1]
            .instructions
            .insert(0, (ValueId(5), clear, Type::Void));
        refused(&mut f, "try");
        let mut f = diamond();
        let call = Instruction::CallStatic {
            symbol: "h".into(),
            args: vec![],
            ret_ty: Type::Void,
        };
        f.blocks[1]
            .instructions
            .insert(0, (ValueId(5), call, Type::Void));
        refused(&mut f, "exception to check");
    }

    #[test]
    fn refuses_what_sees_more_than_the_reference() {
        let to = |symbol: &str| Instruction::CallStatic {
            symbol: symbol.into(),
            args: vec![val(OBJECT.0)],
            ret_ty: Type::Void,
        };
        let one = |name: &str| runtime(name, vec![(val(OBJECT.0), Type::Ref)], Type::I64);
        for (inst, reason) in [
            (
                to("dart:core::WeakReference.new"),
                "weak reference or finalizer",
            ),
            (to("dart:core::Expando.[]="), "weak reference or finalizer"),
            (one("dartforge_identity_hash"), "runtime call"),
            (
                Instruction::AllocCell {
                    value: val(OBJECT.0),
                },
                "captured",
            ),
        ] {
            let mut f = diamond();
            f.blocks[1].instructions[0].1 = inst;
            refused(&mut f, reason);
        }
        let mut f = diamond();
        f.blocks[1].instructions[0].1 = to("h");
        assert!(moved(&mut f).0);
    }

    #[test]
    fn refuses_what_wins_nothing() {
        let mut f = diamond();
        f.blocks[0].terminator = Terminator::Branch(BlockId(1));
        f.blocks.remove(2);
        refused(&mut f, "always published");
    }

    #[test]
    fn the_verifier_accepts_the_result() {
        let mut module = Module::default();
        let mut f = diamond();
        assert!(moved(&mut f).0);
        module.functions.push(f);
        crate::optimize::verify::after(&module, "partial_escape");
    }
}
