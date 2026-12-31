//! Verifier of the whole HIR: flow graph, SSA, physical types and pending
//! exceptions, for every instruction, after each pass
//! (docs/ROTEIRO-OTIMIZACAO-AVANCADA.md, stage 1).
//!
//! `DARTFORGE_HIR_VERIFY=1` turns it on, and the differential harness always
//! does; a compilation of a user does not pay for it. A problem here is always a
//! defect of the compiler: the compilation stops, and the message names the pass,
//! the function and the instruction.
//!
//! What it checks:
//!
//! - **flow graph**: unique blocks, existing destinations;
//! - **SSA**: one definition per value, a definition that dominates each use
//!   (the order inside the block included), and a `phi` with one entry per
//!   predecessor, whose value is available at the end of that predecessor;
//! - **physical types**: the representation of each operand, argument, `phi`
//!   entry and result. The emitter converts silently between representations
//!   (`LlvmEmitter::coerce`), so a scalar in a reference position would become a
//!   fake handle, and a mixed `double`/`int` would become the bits of the other;
//! - **address into an object** (`crate::derived`): it stays where the roots
//!   follow it to its owner;
//! - **pending exception**: after an operation that may throw, nothing with an
//!   effect runs before the check, and in a handler nothing that may throw runs
//!   before the pending exception is cleared.

use super::{
    cfg::{Cfg, successors},
    effects,
    operands::{operand_type, operands, terminator_operands},
};
use crate::hir::*;
use std::collections::{HashMap, HashSet};

/// How many problems one report shows.
const REPORTED: usize = 20;

/// Verifies the module that `pass` left, when the verification is on. Stops the
/// compilation with the problems found.
pub(crate) fn after(module: &Module, pass: &str) {
    if !crate::derived::verifies() {
        return;
    }
    let problems = verify(module);
    assert!(
        problems.is_empty(),
        "HIR verifier after {pass}: {} problems\n{}",
        problems.len(),
        problems[..problems.len().min(REPORTED)].join("\n")
    );
}

/// The problems of the module, in the order of its functions.
pub(crate) fn verify(module: &Module) -> Vec<String> {
    let signatures: HashMap<&str, &Function> = (module.functions.iter())
        .map(|f| (f.symbol.as_str(), f))
        .collect();
    // With tables, the check after each call has already become an `invoke`.
    let do_not_throw = (!module.table_exceptions).then(|| effects::do_not_throw(module));
    let verify_chunk = |functions: &[Function]| {
        let mut problems = Vec::new();
        for f in functions.iter().filter(|f| !f.blocks.is_empty()) {
            match structure(f) {
                Err(e) => problems.push(e),
                Ok(s) => {
                    physical_types(f, &s, &signatures, &mut problems);
                    problems.extend(crate::derived::lost_address(f));
                    if let Some(d) = &do_not_throw {
                        pending_exceptions(f, &s, d, &mut problems);
                    }
                }
            }
        }
        problems
    };
    let size = module.functions.len().div_ceil(super::threads()).max(1);
    std::thread::scope(|s| {
        let parts: Vec<_> = (module.functions.chunks(size))
            .map(|c| s.spawn(|| verify_chunk(c)))
            .collect();
        (parts.into_iter())
            .flat_map(|p| p.join().expect("HIR verifier thread"))
            .collect()
    })
}

/// What [`structure`] computed for a function whose graph and SSA are correct.
pub(super) struct Structure {
    pub cfg: Cfg,
    pub types: HashMap<ValueId, Type>,
}

/// Where a value is defined: the block (`None`: a parameter), the position in it
/// and whether it is a `phi`.
type Definition = (Option<usize>, usize, bool);

/// Checks the flow graph and the SSA of `f`.
pub(super) fn structure(f: &Function) -> Result<Structure, String> {
    let error = |m: String| format!("{}: {m}", f.symbol);
    if f.blocks.is_empty() {
        return Err(error("function without an entry".into()));
    }
    let mut blocks = HashMap::new();
    let mut defs: HashMap<ValueId, Definition> = HashMap::new();
    let mut types = HashMap::new();
    for (v, _, ty) in &f.params {
        if defs.insert(*v, (None, 0, false)).is_some() {
            return Err(error(format!("repeated v{}", v.0)));
        }
        types.insert(*v, *ty);
    }
    for (bi, b) in f.blocks.iter().enumerate() {
        if blocks.insert(b.id, bi).is_some() {
            return Err(error(format!("repeated b{}", b.id.0)));
        }
        let mut ordinary = false;
        for (i, (v, inst, ty)) in b.instructions.iter().enumerate() {
            let phi = matches!(inst, Instruction::Phi { .. });
            if phi && ordinary {
                return Err(error(format!("Phi v{} after an ordinary instruction", v.0)));
            }
            ordinary |= !phi;
            if defs.insert(*v, (Some(bi), i, phi)).is_some() {
                return Err(error(format!("repeated v{}", v.0)));
            }
            types.insert(*v, *ty);
        }
    }
    for b in &f.blocks {
        for s in successors(&b.terminator) {
            if !blocks.contains_key(&s) {
                return Err(error(format!("b{} points to absent b{}", b.id.0, s.0)));
            }
        }
    }
    let cfg = Cfg::new(f);
    let dominance = Dominance::new(&cfg);
    let check = |op: &Operand, bi: usize, pos: usize| -> Result<(), String> {
        let Operand::Val(v) = op else { return Ok(()) };
        let Some(&(origin, i, phi)) = defs.get(v) else {
            return Err(error(format!("missing v{}", v.0)));
        };
        let Some(origin) = origin else { return Ok(()) };
        // In dead blocks, require existence; do not invent dominators.
        let available = !cfg.reachable(bi)
            || if origin == bi {
                phi || i < pos
            } else {
                dominance.dominates(origin, bi)
            };
        if available {
            Ok(())
        } else {
            Err(error(format!(
                "v{} does not dominate use in b{}",
                v.0, f.blocks[bi].id.0
            )))
        }
    };
    for (bi, b) in f.blocks.iter().enumerate() {
        for (pos, (_, inst, _)) in b.instructions.iter().enumerate() {
            if let Instruction::Phi { incoming, .. } = inst {
                let mut entries = HashSet::new();
                for (p, op) in incoming {
                    let Some(&pi) = blocks.get(p) else {
                        return Err(error(format!("missing predecessor b{}", p.0)));
                    };
                    if !cfg.predecessors[bi].contains(&pi) || !entries.insert(pi) {
                        return Err(error(format!(
                            "invalid Phi entry from b{} to b{}",
                            p.0, b.id.0
                        )));
                    }
                    check(op, pi, f.blocks[pi].instructions.len())?;
                }
                // A dead predecessor needs no entry: `mem2reg` gives it none, and
                // the cleanup that follows removes the block.
                let covered = |p: &usize| entries.contains(p) || !cfg.reachable(*p);
                if !cfg.predecessors[bi].iter().all(covered) {
                    return Err(error(format!(
                        "Phi in b{} does not cover the predecessors",
                        b.id.0
                    )));
                }
            } else {
                let mut result = Ok(());
                operands(inst, &mut |op| {
                    if result.is_ok() {
                        result = check(op, bi, pos);
                    }
                });
                result?;
            }
        }
        let mut result = Ok(());
        terminator_operands(&b.terminator, &mut |op| {
            if result.is_ok() {
                result = check(op, bi, b.instructions.len());
            }
        });
        result?;
    }
    Ok(Structure { cfg, types })
}

/// Dominance in constant time: the interval of each block in a walk of the
/// dominator tree.
struct Dominance(Vec<(usize, usize)>);

impl Dominance {
    fn new(cfg: &Cfg) -> Dominance {
        let children = cfg.children();
        let mut interval = vec![(usize::MAX, 0); children.len()];
        let mut time = 0;
        let mut stack = vec![(0, false)];
        while let Some((b, leaving)) = stack.pop() {
            if leaving {
                interval[b].1 = time;
                continue;
            }
            interval[b].0 = time;
            time += 1;
            stack.push((b, true));
            stack.extend(children[b].iter().map(|&c| (c, false)));
        }
        Dominance(interval)
    }

    /// Does `a` dominate `b` (every path from the entry to `b` goes through `a`)?
    fn dominates(&self, a: usize, b: usize) -> bool {
        let ((start, end), (b, _)) = (self.0[a], self.0[b]);
        start <= b && b < end
    }
}

/// What a position accepts.
#[derive(Clone, Copy, Debug)]
enum Accepts {
    /// A value in this representation.
    Is(Type),
    /// Any value that fits in a heap word: the emitter writes its bits.
    Word,
    /// An `int`, or a `bool`, which extends to 0 or 1.
    Bits,
}

/// Do two representations carry the same value (a `bool` in `i1` and in `i8`)?
fn same(a: Type, b: Type) -> bool {
    a == b || matches!((a, b), (Type::I1 | Type::I8, Type::I1 | Type::I8))
}

/// Checks the representation of the operands and of the results of `f`.
fn physical_types(
    f: &Function,
    s: &Structure,
    signatures: &HashMap<&str, &Function>,
    problems: &mut Vec<String>,
) {
    use Accepts::{Bits, Is, Word};
    let mut locals: HashMap<ValueId, Type> = HashMap::new();
    for (v, inst, _) in f.blocks.iter().flat_map(|b| &b.instructions) {
        if let Instruction::Alloca(t) = inst {
            locals.insert(*v, *t);
        }
    }
    let fits = |op: &Operand, accepts: Accepts| {
        let Some(ty) = operand_type(op, &s.types) else {
            return false;
        };
        match accepts {
            Word => !matches!(ty, Type::Void | Type::Ptr) && !ty.is_vector(),
            Bits => matches!(ty, Type::I64 | Type::I1 | Type::I8),
            Is(wanted) => {
                same(ty, wanted)
                    // `null` is the zero word, and an `int` constant is the word itself.
                    || match op {
                        Operand::Constant(Constant::Null) => !wanted.is_vector(),
                        Operand::Constant(Constant::Int(_)) => {
                            matches!(wanted, Type::I1 | Type::I8)
                        }
                        Operand::Constant(Constant::Bool(_)) => wanted == Type::I64,
                        _ => false,
                    }
            }
        }
    };
    for b in &f.blocks {
        for (v, inst, ty) in &b.instructions {
            let mut expect = |what: &str, op: &Operand, accepts: Accepts| {
                if !fits(op, accepts) {
                    problems.push(format!(
                        "{}: v{} in b{}: {what} is {op:?} ({:?}), expected {accepts:?}: {}",
                        f.symbol,
                        v.0,
                        b.id.0,
                        operand_type(op, &s.types),
                        brief(inst)
                    ));
                }
            };
            operand_types(inst, *ty, &s.types, &locals, signatures, &mut expect);
            if let Some(e) = wrong_signature(inst, signatures) {
                problems.push(format!("{}: v{} in b{}: {e}", f.symbol, v.0, b.id.0));
            }
            let natural = match inst {
                Instruction::Simd { op, args } => simd(*op, args, *ty, &s.types).1,
                Instruction::And(..) | Instruction::Or(..) | Instruction::Xor(..)
                    if same(*ty, Type::I1) =>
                {
                    None
                }
                _ => result_type(inst),
            };
            if let Some(natural) = natural
                && !same(natural, *ty)
            {
                problems.push(format!(
                    "{}: v{} in b{} is recorded as {ty:?}, but gives {natural:?}: {}",
                    f.symbol,
                    v.0,
                    b.id.0,
                    brief(inst)
                ));
            }
        }
        let expected = match &b.terminator {
            Terminator::Return(Some(op)) if f.return_ty != Type::Void => {
                Some(("return", op, Is(f.return_ty)))
            }
            Terminator::CondBranch { cond, .. } => Some(("condition", cond, Is(Type::I1))),
            Terminator::Switch { val, .. } => Some(("switch", val, Is(Type::I64))),
            Terminator::Throw(op) => Some(("throw", op, Is(Type::Ref))),
            _ => None,
        };
        if let Some((what, op, accepts)) = expected
            && !fits(op, accepts)
        {
            problems.push(format!(
                "{}: {what} of b{} is {op:?} ({:?}), expected {accepts:?}",
                f.symbol,
                b.id.0,
                operand_type(op, &s.types)
            ));
        }
    }
}

/// The representations of the operands of a SIMD operation (`llvm/simd.rs`) and
/// the one of its result, when `ty`, the recorded one, is not what says it.
fn simd(
    op: OpSimd,
    args: &[Operand],
    ty: Type,
    types: &HashMap<ValueId, Type>,
) -> (Vec<Type>, Option<Type>) {
    use OpSimd as S;
    use Type::{F64, I1, I64, V2F64, V4F32, V4I32};
    let of = |i: usize| args.get(i).and_then(|a| operand_type(a, types));
    let vector = (0..args.len()).filter_map(of).find(|t| t.is_vector());
    let v = vector.unwrap_or(ty);
    let lane = |v: Type| if v == V4I32 { I64 } else { F64 };
    let lanes = if v == V2F64 { 2 } else { 4 };
    match op {
        S::Add
        | S::Sub
        | S::Mul
        | S::Div
        | S::And
        | S::Or
        | S::Xor
        | S::AndNot
        | S::Min
        | S::Max
        | S::ShuffleMix(_) => (vec![v; 2], Some(v)),
        S::Cmp(_) | S::CmpInt(_) => (vec![v; 2], Some(V4I32)),
        S::Clamp => (vec![v; 3], Some(v)),
        S::Neg | S::Abs | S::Sqrt | S::Recip | S::RecipSqrt | S::Not | S::Shuffle(_) => {
            (vec![v], Some(v))
        }
        S::Scale => (vec![v, F64], Some(v)),
        S::Hint(_) => (vec![v], Some(lane(v))),
        S::WithHint(_) => (vec![v, lane(v)], Some(v)),
        S::Flag(_) | S::Any | S::All => (vec![V4I32], Some(I1)),
        S::WithFlag(_) => (vec![V4I32, I1], Some(V4I32)),
        S::Shifts(_) => (vec![V4I32, I64], Some(V4I32)),
        S::Builds => (vec![lane(ty); lanes], None),
        S::BuildsFlags => (vec![I1; 4], Some(V4I32)),
        S::Splat => (vec![lane(ty)], None),
        S::Zero => (Vec::new(), None),
        S::SignMask => (vec![v], Some(I64)),
        S::Select => {
            let chosen = of(1).unwrap_or(ty);
            (vec![V4I32, chosen, chosen], Some(chosen))
        }
        S::Bits | S::Converts => (vec![v], None),
        S::Loads => (vec![I64; 2], None),
        S::Writes => (vec![I64, I64, v], Some(Type::Void)),
        S::IntToFloat => (vec![V4I32], Some(V4F32)),
        S::FloatToInt => (vec![V4F32], Some(V4I32)),
        S::InInt32Range => (vec![V4F32], Some(I1)),
    }
}

/// The call that does not have the signature of its target: a function of the
/// module, or the declaration of a runtime extern. LLVM takes any signature at a
/// call, so it would not refuse one.
fn wrong_signature(inst: &Instruction, signatures: &HashMap<&str, &Function>) -> Option<String> {
    let (name, given, wanted) = match inst {
        Instruction::CallStatic {
            symbol,
            args,
            ret_ty,
        } => {
            let callee = signatures.get(symbol.as_str())?;
            (
                symbol,
                (vec![""; args.len()], ret_ty.llvm_ir()),
                (vec![""; callee.params.len()], callee.return_ty.llvm_ir()),
            )
        }
        Instruction::CallRuntime { name, args, ret_ty }
        | Instruction::DeclaredFieldCall {
            name, args, ret_ty, ..
        } => {
            let (parameters, result) = extern_signatures().get(name.as_str())?;
            let given = args.iter().map(|(_, t)| t.llvm_ir()).collect();
            (
                name,
                (given, ret_ty.llvm_ir()),
                (parameters.clone(), *result),
            )
        }
        _ => return None,
    };
    (given != wanted).then(|| format!("call of @{name} as {given:?}, declared {wanted:?}"))
}

/// The types of a signature, as LLVM writes them: the parameters and the result.
type Signature = (Vec<&'static str>, &'static str);

/// The signature of each runtime extern, from its declaration.
fn extern_signatures() -> &'static HashMap<&'static str, Signature> {
    static TABLE: std::sync::OnceLock<HashMap<&'static str, Signature>> =
        std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let word = |text: &'static str| text.split_whitespace().next().unwrap_or_default();
        (crate::llvm::externs::EXTERNS.iter())
            .filter_map(|e| {
                let (result, rest) = e.decl.strip_prefix("declare ")?.split_once('@')?;
                let (_, parameters) = rest.split_once('(')?;
                let parameters = parameters.split(')').next()?.split(',').map(word);
                let parameters = parameters.filter(|p| !p.is_empty()).collect();
                Some((e.name(), (parameters, result.split_whitespace().last()?)))
            })
            .collect()
    })
}

/// The instruction in one short line.
fn brief(inst: &Instruction) -> String {
    let text = format!("{inst:?}");
    match text.char_indices().nth(160) {
        Some((i, _)) => format!("{}…", &text[..i]),
        None => text,
    }
}

/// Calls `expect` with each operand of `inst` and what its position accepts.
fn operand_types(
    inst: &Instruction,
    ty: Type,
    types: &HashMap<ValueId, Type>,
    locals: &HashMap<ValueId, Type>,
    signatures: &HashMap<&str, &Function>,
    expect: &mut dyn FnMut(&str, &Operand, Accepts),
) {
    use Accepts::{Bits, Is, Word};
    use Instruction as I;
    use Type::{F64, I1, I64, Ptr, Ref};
    match inst {
        I::Add(a, b)
        | I::Sub(a, b)
        | I::Mul(a, b)
        | I::SDiv(a, b)
        | I::SRem(a, b)
        | I::Shl(a, b)
        | I::AShr(a, b)
        | I::LShr(a, b)
        | I::And(a, b)
        | I::Or(a, b)
        | I::Xor(a, b) => {
            // A word that is a small `int` or a reference: its tag and its value.
            let tagged = matches!(inst, I::And(..) | I::AShr(..))
                && *b == Operand::Constant(Constant::Int(1));
            // `bool`s too in the bitwise operations, also where the result is read as a
            // number.
            let bits = matches!(inst, I::And(..) | I::Or(..) | I::Xor(..));
            let accepts = match bits {
                true if same(ty, I1) => Is(I1),
                true => Bits,
                false => Is(I64),
            };
            expect("operand 0", a, if tagged { Word } else { accepts });
            expect("operand 1", b, accepts);
        }
        // Integers, `bool`s and the identity of references.
        I::ICmp(_, a, b) => {
            expect("operand 0", a, Word);
            expect("operand 1", b, Word);
        }
        I::FAdd(a, b) | I::FSub(a, b) | I::FMul(a, b) | I::FDiv(a, b) | I::FCmp(_, a, b) => {
            expect("operand 0", a, Is(F64));
            expect("operand 1", b, Is(F64));
        }
        I::Neg(a) | I::Not(a) | I::IntToDouble(a) => expect("operand", a, Is(I64)),
        I::FNeg(a) | I::DoubleToInt(a) => expect("operand", a, Is(F64)),
        I::LNot(a) => expect("operand", a, Is(I1)),
        I::ZExt { op, from, .. } | I::Trunc { op, from, .. } | I::Box { op, from } => {
            expect("operand", op, Is(*from));
        }
        I::Bitcast { op, .. } => expect("operand", op, Word),
        I::Unbox { op, .. } | I::CheckNotNull(op) => expect("operand", op, Is(Ref)),
        I::IsClass { object, .. } => expect("object", object, Is(Ref)),
        I::ArcCopy { value } | I::ArcDrop { value } | I::ArcMove { value } => {
            expect("value", value, Is(Ref));
        }
        I::ArcLoadStrong { slot } => {
            if let StrongSlot::Frame { frame, .. } = slot {
                expect("frame", frame, Is(I64));
            }
        }
        I::ArcStoreStrong { slot, value, .. } => {
            if let StrongSlot::Frame { frame, .. } = slot {
                expect("frame", frame, Is(I64));
            }
            expect("value", value, Is(Ref));
        }
        I::AllocObject { fields, .. } => fields.iter().for_each(|o| expect("field", o, Word)),
        I::AllocList { elements } => {
            for (o, tag) in elements {
                expect("element", o, if *tag == 3 { Is(Ref) } else { Word });
            }
        }
        I::AllocRecord { elements } => {
            (elements.iter()).for_each(|(o, _)| expect("field", o, Is(Ref)));
        }
        I::AllocCell { value } => expect("value", value, Word),
        I::AllocEnv { values } => values.iter().for_each(|o| expect("capture", o, Word)),
        I::AllocClosure { env, .. } | I::AllocClosureTyped { env, .. } | I::EnvGet { env, .. } => {
            expect("environment", env, Is(Ref));
        }
        I::TypedCall { target, args, .. } => {
            expect("target", target, Is(I64));
            args.iter().for_each(|(o, t)| expect("argument", o, Is(*t)));
        }
        I::Load { ptr, ty } => {
            expect("address", ptr, Is(Ptr));
            if let Operand::Val(p) = ptr
                && let Some(t) = locals.get(p)
                && !same(*t, *ty)
            {
                expect("local", &Operand::Val(*p), Is(*ty));
            }
        }
        I::Store { ptr, val } => {
            expect("address", ptr, Is(Ptr));
            if let Operand::Val(p) = ptr
                && let Some(t) = locals.get(p)
            {
                expect("stored value", val, Is(*t));
            }
        }
        I::GetField { object, .. } => expect("object", object, Is(Ref)),
        I::SetField { object, value, .. } => {
            expect("object", object, Is(Ref));
            expect("value", value, Word);
        }
        I::GetListElement { list, index } => {
            expect("list", list, Is(Ref));
            expect("index", index, Is(I64));
        }
        I::SetListElement { list, index, value } => {
            expect("list", list, Is(Ref));
            expect("index", index, Is(I64));
            expect("value", value, Word);
        }
        I::CellGet { cell } => expect("cell", cell, Is(Ref)),
        I::CellSet { cell, value } => {
            expect("cell", cell, Is(Ref));
            expect("value", value, Word);
        }
        I::CallStatic { symbol, args, .. } => {
            let callee = signatures.get(symbol.as_str());
            for (i, o) in args.iter().enumerate() {
                let parameter = callee.and_then(|f| f.params.get(i));
                expect("argument", o, parameter.map_or(Word, |p| Is(p.2)));
            }
        }
        I::CallInterface { receiver, args, .. } | I::CallDynamic { receiver, args, .. } => {
            expect("receiver", receiver, Is(Ref));
            args.iter().for_each(|o| expect("argument", o, Is(Ref)));
        }
        I::CallClosure {
            closure,
            args,
            tuple_types,
            ..
        } => {
            expect("closure", closure, Is(Ref));
            args.iter().for_each(|o| expect("argument", o, Is(Ref)));
            expect("type tuple", tuple_types, Is(I64));
        }
        I::CallSelector {
            recv,
            args,
            tuple_types,
            ..
        } => {
            expect("receiver", recv, Is(Ref));
            args.iter().for_each(|o| expect("argument", o, Is(Ref)));
            expect("type tuple", tuple_types, Is(I64));
        }
        I::CallClosureForward {
            closure: object,
            args,
            desc,
            ..
        }
        | I::CallSelectorForward {
            recv: object,
            args,
            desc,
            ..
        } => {
            expect("receiver", object, Is(Ref));
            expect("argument vector", args, Is(Ptr));
            expect("descriptor", desc, Is(Ptr));
        }
        // A word position takes the bits of any value; the others are exact.
        I::CallRuntime { args, .. } | I::DeclaredFieldCall { args, .. } => {
            for (o, t) in args {
                expect("argument", o, if *t == I64 { Word } else { Is(*t) });
            }
        }
        I::StoreGlobal { val, ty, .. } => expect("value", val, Is(*ty)),
        I::Phi { incoming, ty } => {
            incoming
                .iter()
                .for_each(|(_, o)| expect("entry", o, Is(*ty)));
        }
        I::LoadIndexed { base, index } => {
            expect("base", base, Is(Ptr));
            expect("index", index, Is(I64));
        }
        I::NativeCall { target, args, .. } => {
            expect("target", target, Is(I64));
            (args.iter()).for_each(|(o, t)| expect("argument", o, Is(t.hir_type())));
        }
        I::NativeLoad { address, index, .. } => {
            expect("address", address, Is(I64));
            expect("index", index, Is(I64));
        }
        I::NativeWrite {
            address,
            index,
            ty,
            value,
        } => {
            expect("address", address, Is(I64));
            expect("index", index, Is(I64));
            expect("value", value, Is(ty.hir_type()));
        }
        I::CompositeNativeCall {
            target, args, dest, ..
        } => {
            expect("target", target, Is(I64));
            (args.iter()).for_each(|(o, t)| expect("argument", o, Is(t.hir_type())));
            dest.iter().for_each(|o| expect("destination", o, Is(I64)));
        }
        // A text, or an `int` written in decimal.
        I::ConcatStrings { parts } => {
            for o in parts {
                let int = operand_type(o, types) == Some(I64);
                expect("part", o, Is(if int { I64 } else { Ref }));
            }
        }
        I::Simd { op, args } => {
            for (i, (o, t)) in args.iter().zip(simd(*op, args, ty, types).0).enumerate() {
                expect(&format!("operand {i}"), o, Is(t));
            }
        }
        I::Const(_)
        | I::Alloca(_)
        | I::LoadGlobal { .. }
        | I::TearOff { .. }
        | I::ConstArray(_)
        | I::FunctionTable(_) => {}
    }
}

/// The representation the instruction gives; `None` when the recorded type is
/// what says it (a word read from the heap, a SIMD operation).
fn result_type(inst: &Instruction) -> Option<Type> {
    use Instruction as I;
    Some(match inst {
        I::Const(Constant::Int(_) | Constant::Function(_)) => Type::I64,
        I::Const(Constant::Double(_)) => Type::F64,
        I::Const(Constant::Bool(_)) => Type::I1,
        I::Const(Constant::Null | Constant::String(_) | Constant::StringWtf8(_)) => Type::Ref,
        I::Add(..)
        | I::Sub(..)
        | I::Mul(..)
        | I::SDiv(..)
        | I::SRem(..)
        | I::Shl(..)
        | I::AShr(..)
        | I::LShr(..)
        | I::And(..)
        | I::Or(..)
        | I::Xor(..)
        | I::Neg(_)
        | I::Not(_)
        | I::DoubleToInt(_) => Type::I64,
        I::FAdd(..) | I::FSub(..) | I::FMul(..) | I::FDiv(..) | I::FNeg(_) | I::IntToDouble(_) => {
            Type::F64
        }
        I::ICmp(..) | I::FCmp(..) | I::LNot(_) | I::IsClass { .. } => Type::I1,
        I::ZExt { to, .. } | I::Trunc { to, .. } | I::Unbox { to, .. } => *to,
        I::ArcCopy { .. }
        | I::ArcMove { .. }
        | I::ArcLoadStrong { .. }
        | I::Box { .. }
        | I::AllocObject { .. }
        | I::AllocList { .. }
        | I::AllocRecord { .. }
        | I::AllocCell { .. }
        | I::AllocEnv { .. }
        | I::ConcatStrings { .. }
        | I::AllocClosure { .. }
        | I::AllocClosureTyped { .. }
        | I::TearOff { .. }
        | I::CallSelector { .. }
        | I::CallClosureForward { .. }
        | I::CallSelectorForward { .. } => Type::Ref,
        I::ArcDrop { .. }
        | I::ArcStoreStrong { .. }
        | I::Store { .. }
        | I::SetField { .. }
        | I::SetListElement { .. }
        | I::CellSet { .. }
        | I::StoreGlobal { .. }
        | I::NativeWrite { .. } => Type::Void,
        I::Alloca(_) | I::ConstArray(_) | I::FunctionTable(_) => Type::Ptr,
        I::Load { ty, .. } | I::LoadGlobal { ty, .. } | I::Phi { ty, .. } => *ty,
        I::TypedCall { ret, .. } => *ret,
        I::CallStatic { ret_ty, .. }
        | I::CallInterface { ret_ty, .. }
        | I::CallDynamic { ret_ty, .. }
        | I::CallClosure { ret_ty, .. }
        | I::CallRuntime { ret_ty, .. }
        | I::DeclaredFieldCall { ret_ty, .. } => *ret_ty,
        I::NativeCall { ret, .. } => ret.hir_type(),
        I::NativeLoad { ty, .. } => ty.hir_type(),
        I::CompositeNativeCall { ret, dest, .. } => {
            if dest.is_some() {
                Type::Void
            } else {
                ret.hir_type()
            }
        }
        I::Bitcast { .. }
        | I::GetField { .. }
        | I::GetListElement { .. }
        | I::CellGet { .. }
        | I::EnvGet { .. }
        | I::LoadIndexed { .. }
        | I::CheckNotNull(_)
        | I::Simd { .. } => return None,
    })
}

/// The state of the pending exception, as the set of those that the paths to a
/// point leave.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Pending {
    /// Some path arrives with none.
    clear: bool,
    /// The operation that may have left one that nobody checked yet.
    unchecked: Option<ValueId>,
    /// Some path arrives with one that is known to be there: a handler.
    raised: bool,
}

impl Pending {
    const CLEAR: Pending = Pending {
        clear: true,
        unchecked: None,
        raised: false,
    };
    const RAISED: Pending = Pending {
        clear: false,
        unchecked: None,
        raised: true,
    };

    /// Adds the paths of `other`. The operation found first stays, so that a walk
    /// of the graph ends.
    fn join(&mut self, other: Pending) -> bool {
        let before = *self;
        self.clear |= other.clear;
        self.unchecked = self.unchecked.or(other.unchecked);
        self.raised |= other.raised;
        *self != before
    }
}

/// The operations whose errors the lowering tests before them: what the emitter
/// writes for the operation itself does not touch the pending exception.
fn guarded(inst: &Instruction) -> bool {
    matches!(
        inst,
        Instruction::SDiv(..) | Instruction::SRem(..) | Instruction::DoubleToInt(_)
    )
}

/// The externs that always leave a pending exception.
fn always_throws(name: &str) -> bool {
    matches!(
        name,
        "dartforge_exception_throw"
            | "dartforge_throw_with_stack_trace"
            | "dartforge_arc_throw_ref_v1"
            | "dartforge_arc_throw_with_stack_trace_ref_v1"
            | "dartforge_js_rethrow"
            | "dartforge_js_throw"
            | "dartforge_native_Error_throwWithStackTrace"
    )
}

/// Checks the pending exception on every path: nothing with an effect runs
/// between an operation that may throw and its check, and nothing that may throw
/// runs in a handler before the clear, where the exception of one would pass for
/// that of the other. A block that leaves the function needs no check: that is
/// the caller's.
fn pending_exceptions(
    f: &Function,
    s: &Structure,
    do_not_throw: &HashSet<String>,
    problems: &mut Vec<String>,
) {
    let position: HashMap<BlockId, usize> = (f.blocks.iter().enumerate())
        .map(|(i, b)| (b.id, i))
        .collect();
    let mut entry = vec![Pending::default(); f.blocks.len()];
    entry[0] = Pending::CLEAR;
    let mut work = vec![0];
    let mut reached = s.cfg.rpo.clone();
    while let Some(bi) = work.pop() {
        for (target, state) in
            pending_after(&f.blocks[bi], entry[bi], do_not_throw, &mut |_, _, _| {})
        {
            let target = position[&target];
            if entry[target].join(state) {
                work.push(target);
            }
        }
    }
    reached.retain(|&b| entry[b] != Pending::default());
    for bi in reached {
        let b = &f.blocks[bi];
        pending_after(b, entry[bi], do_not_throw, &mut |v, inst, origin| {
            let when = match origin {
                Some(origin) => format!(
                    "before the check of the exception of v{} ({})",
                    origin.0,
                    (f.blocks.iter().flat_map(|b| &b.instructions))
                        .find(|(v, _, _)| *v == origin)
                        .map_or(String::new(), |(_, i, _)| brief(i))
                ),
                None => "with an exception pending".to_string(),
            };
            problems.push(format!(
                "{}: v{} in b{} runs {when}: {}",
                f.symbol,
                v.0,
                b.id.0,
                brief(inst)
            ));
        });
    }
}

/// The state of the pending exception that `b` gives each of its successors, given
/// the one at its entry. Calls `report` with each instruction that may not run
/// there, and the operation whose exception was not checked, if that is why.
fn pending_after(
    b: &BasicBlock,
    entry: Pending,
    do_not_throw: &HashSet<String>,
    report: &mut dyn FnMut(ValueId, &Instruction, Option<ValueId>),
) -> Vec<(BlockId, Pending)> {
    let mut state = entry;
    // The last check, while nothing changes what it read.
    let mut check = None;
    for (v, inst, _) in &b.instructions {
        if effects::is_check(inst) {
            check = Some((*v, state));
            state = Pending {
                clear: state.clear || state.unchecked.is_some(),
                unchecked: None,
                raised: state.raised,
            };
            continue;
        }
        let name = match inst {
            Instruction::CallRuntime { name, .. } => name.as_str(),
            _ => "",
        };
        match name {
            "dartforge_exception_clear" => {
                (state, check) = (Pending::CLEAR, None);
                continue;
            }
            // Read the pending exception.
            "dartforge_exception_peek_ref"
            | "dartforge_exception_catchable"
            | "dartforge_stack_trace_get"
                if state.unchecked.is_none() =>
            {
                continue;
            }
            _ => {}
        }
        // A `throw` of the error that the last operation built: when its constructor
        // throws, the runtime keeps that exception.
        let throws_unchecked = |origin| {
            always_throws(name)
                && matches!(inst, Instruction::CallRuntime { args, .. }
                    if matches!(args.first(), Some((Operand::Val(v), _)) if *v == origin))
        };
        if state
            .unchecked
            .is_some_and(|origin| !throws_unchecked(origin))
            && !runs_with_pending_exception(inst)
        {
            report(*v, inst, state.unchecked);
        }
        if always_throws(name) {
            // Replaces the pending exception.
            (state, check) = (Pending::RAISED, None);
        } else if effects::instruction_throws(inst, do_not_throw) && !guarded(inst) {
            if state.raised {
                report(*v, inst, None);
            }
            state.unchecked = Some(*v);
            check = None;
        }
    }
    let same = |state| (successors(&b.terminator).into_iter().map(|t| (t, state))).collect();
    let (
        Some((check, before)),
        Terminator::CondBranch {
            cond: Operand::Val(cond),
            then_block,
            else_block,
        },
    ) = (check, &b.terminator)
    else {
        return same(state);
    };
    let zero = |o: &Operand| matches!(o, Operand::Constant(Constant::Int(0)));
    let read = |o: &Operand| *o == Operand::Val(check);
    let comparison = b.instructions.iter().find(|(v, _, _)| v == cond);
    let (raised, clear) = match comparison.map(|(_, i, _)| i) {
        _ if *cond == check => (then_block, else_block),
        Some(Instruction::ICmp(ICmpOp::Ne, a, b)) if read(a) && zero(b) => (then_block, else_block),
        Some(Instruction::ICmp(ICmpOp::Eq, a, b)) if read(a) && zero(b) => (else_block, then_block),
        _ => return same(state),
    };
    let mut edges = Vec::new();
    if before.raised || before.unchecked.is_some() {
        edges.push((*raised, Pending::RAISED));
    }
    if before.clear || before.unchecked.is_some() {
        edges.push((*clear, Pending::CLEAR));
    }
    edges
}

/// May the instruction run with an exception pending and not yet checked? Only
/// what neither is observable nor depends on the result of the operation that
/// threw.
fn runs_with_pending_exception(inst: &Instruction) -> bool {
    use Instruction as I;
    // The cells of the handles of a native call go away on every path.
    if let I::CallRuntime { name, .. } = inst
        && name.starts_with("dartforge_ffi_handles_close")
    {
        return true;
    }
    matches!(
        inst,
        // A box only allocates, and only the code that the check leaves uses it.
        I::Box { .. }
            | I::Const(_)
            | I::Phi { .. }
            | I::Alloca(_)
            | I::Load { .. }
            | I::LoadGlobal { .. }
            | I::Add(..)
            | I::Sub(..)
            | I::Mul(..)
            | I::SDiv(..)
            | I::SRem(..)
            | I::DoubleToInt(_)
            | I::Shl(..)
            | I::AShr(..)
            | I::LShr(..)
            | I::And(..)
            | I::Or(..)
            | I::Xor(..)
            | I::Neg(_)
            | I::Not(_)
            | I::FAdd(..)
            | I::FSub(..)
            | I::FMul(..)
            | I::FDiv(..)
            | I::FNeg(_)
            | I::ICmp(..)
            | I::FCmp(..)
            | I::LNot(_)
            | I::IntToDouble(_)
            | I::ZExt { .. }
            | I::Trunc { .. }
            | I::Bitcast { .. }
            | I::ConstArray(_)
            | I::FunctionTable(_)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn val(v: u32) -> Operand {
        Operand::Val(ValueId(v))
    }

    fn block(
        id: u32,
        instructions: Vec<(u32, Instruction, Type)>,
        terminator: Terminator,
    ) -> BasicBlock {
        BasicBlock {
            id: BlockId(id),
            instructions: (instructions.into_iter())
                .map(|(v, i, t)| (ValueId(v), i, t))
                .collect(),
            terminator,
        }
    }

    fn function(params: &[Type], return_ty: Type, blocks: Vec<BasicBlock>) -> Function {
        Function {
            symbol: "f".into(),
            name: "f".into(),
            debug_info: None,
            params: (params.iter().enumerate())
                .map(|(i, t)| (ValueId(i as u32), format!("p{i}"), *t))
                .collect(),
            return_ty,
            blocks,
        }
    }

    fn call(symbol: &str) -> Instruction {
        Instruction::CallStatic {
            symbol: symbol.into(),
            args: vec![],
            ret_ty: Type::Ref,
        }
    }

    fn pending() -> Instruction {
        Instruction::CallRuntime {
            name: "dartforge_exception_pending".into(),
            args: vec![],
            ret_ty: Type::I8,
        }
    }

    /// The problems of a module with `f` alone.
    fn problems(f: Function) -> Vec<String> {
        let mut m = Module::new();
        m.functions.push(f);
        verify(&m)
    }

    /// `r = g(); if (pending) return null; o.field0 = r; return r;`
    fn checked_call() -> Function {
        function(
            &[Type::Ref],
            Type::Ref,
            vec![
                block(
                    0,
                    vec![(1, call("g"), Type::Ref), (2, pending(), Type::I8)],
                    Terminator::CondBranch {
                        cond: val(2),
                        then_block: BlockId(1),
                        else_block: BlockId(2),
                    },
                ),
                block(
                    1,
                    vec![],
                    Terminator::Return(Some(Operand::Constant(Constant::Null))),
                ),
                block(
                    2,
                    vec![(
                        3,
                        Instruction::SetField {
                            object: val(0),
                            index: 0,
                            value: val(1),
                        },
                        Type::Void,
                    )],
                    Terminator::Return(Some(val(1))),
                ),
            ],
        )
    }

    #[test]
    fn an_unchecked_exception_is_found_on_any_path() {
        assert_eq!(problems(checked_call()), Vec::<String>::new());
        // The check removed: the store runs with the exception pending, in the
        // next block.
        let mut f = checked_call();
        f.blocks[0].instructions.pop();
        f.blocks[0].terminator = Terminator::Branch(BlockId(2));
        f.blocks.remove(1);
        let found = problems(f);
        assert!(
            found.len() == 1 && found[0].contains("before the check of the exception of v1"),
            "{found:?}"
        );
        // A call of a function that does not throw needs no check.
        let mut m = Module::new();
        let mut f = checked_call();
        f.blocks[0].instructions.pop();
        f.blocks[0].terminator = Terminator::Branch(BlockId(2));
        f.blocks.remove(1);
        m.functions.push(f);
        let mut g = function(
            &[],
            Type::Ref,
            vec![block(
                0,
                vec![],
                Terminator::Return(Some(Operand::Constant(Constant::Null))),
            )],
        );
        g.symbol = "g".into();
        m.functions.push(g);
        assert_eq!(verify(&m), Vec::<String>::new());
    }

    #[test]
    fn a_handler_clears_the_exception_before_what_may_throw() {
        let clear = || Instruction::CallRuntime {
            name: "dartforge_exception_clear".into(),
            args: vec![],
            ret_ty: Type::Void,
        };
        let handler = |instructions: Vec<(u32, Instruction, Type)>| {
            let mut f = checked_call();
            f.blocks[1].instructions = (instructions.into_iter())
                .map(|(v, i, t)| (ValueId(v), i, t))
                .collect();
            problems(f)
        };
        let cleared = handler(vec![(8, clear(), Type::Void), (9, call("g"), Type::Ref)]);
        assert_eq!(cleared, Vec::<String>::new());
        let found = handler(vec![(9, call("g"), Type::Ref), (8, clear(), Type::Void)]);
        assert!(
            found.len() == 1 && found[0].contains("v9 in b1 runs with an exception pending"),
            "{found:?}"
        );
    }

    #[test]
    fn a_throw_needs_no_check_of_the_constructor_of_its_error() {
        let runtime = |name: &str, args| Instruction::CallRuntime {
            name: name.into(),
            args,
            ret_ty: Type::Ref,
        };
        let null = Operand::Constant(Constant::Null);
        let thrown = |error: Operand| {
            problems(function(
                &[Type::Ref],
                Type::Void,
                vec![block(
                    0,
                    vec![
                        (
                            1,
                            runtime(
                                "dartforge_argument_error_new",
                                vec![(null.clone(), Type::Ref), (null.clone(), Type::Ref)],
                            ),
                            Type::Ref,
                        ),
                        (
                            2,
                            runtime(
                                "dartforge_exception_throw",
                                vec![
                                    (error, Type::I64),
                                    (Operand::Constant(Constant::Int(3)), Type::I8),
                                ],
                            ),
                            Type::Void,
                        ),
                    ],
                    Terminator::Return(None),
                )],
            ))
        };
        let unchecked = |found: Vec<String>| {
            (found.iter()).any(|p| p.contains("v2 in b0 runs before the check"))
        };
        assert!(!unchecked(thrown(val(1))));
        assert!(unchecked(thrown(val(0))));
    }

    #[test]
    fn a_pending_exception_reaches_the_effects_of_a_loop() {
        // b0 -> b1 { o.field0 = null; g() } -> b1: the store of the next
        // iteration runs with the exception of the call pending.
        let f = function(
            &[Type::Ref],
            Type::Void,
            vec![
                block(0, vec![], Terminator::Branch(BlockId(1))),
                block(
                    1,
                    vec![
                        (
                            1,
                            Instruction::SetField {
                                object: val(0),
                                index: 0,
                                value: Operand::Constant(Constant::Null),
                            },
                            Type::Void,
                        ),
                        (2, call("g"), Type::Ref),
                    ],
                    Terminator::Branch(BlockId(1)),
                ),
            ],
        );
        assert!(problems(f)[0].contains("v1 in b1 runs before the check of the exception of v2"));
    }

    #[test]
    fn a_scalar_in_a_reference_position_is_refused() {
        // The emitter would print the `int` as a handle.
        let mut f = checked_call();
        f.params[0].2 = Type::I64;
        assert!(problems(f)[0].contains("object is Val(ValueId(0))"));
        // A `phi` that mixes representations.
        let phi = |entry: Operand, ty: Type| {
            function(
                &[Type::I1, Type::I64, Type::F64],
                Type::Void,
                vec![
                    block(
                        0,
                        vec![],
                        Terminator::CondBranch {
                            cond: val(0),
                            then_block: BlockId(1),
                            else_block: BlockId(2),
                        },
                    ),
                    block(1, vec![], Terminator::Branch(BlockId(2))),
                    block(
                        2,
                        vec![(
                            3,
                            Instruction::Phi {
                                incoming: vec![(BlockId(0), val(1)), (BlockId(1), entry)],
                                ty: Type::I64,
                            },
                            ty,
                        )],
                        Terminator::Return(None),
                    ),
                ],
            )
        };
        let int = Operand::Constant(Constant::Int(3));
        assert_eq!(problems(phi(int.clone(), Type::I64)), Vec::<String>::new());
        assert!(problems(phi(val(2), Type::I64))[0].contains("entry is Val(ValueId(2))"));
        assert!(problems(phi(int, Type::Ref))[0].contains("recorded as Ref, but gives I64"));
    }

    #[test]
    fn a_definition_must_dominate_its_uses() {
        let mut f = checked_call();
        f.blocks[0].terminator = Terminator::Branch(BlockId(9));
        assert!(problems(f)[0].contains("absent b9"));
        // Defined in one arm and used in the join.
        let mut f = checked_call();
        let v = f.blocks[2].instructions.remove(0);
        f.blocks[1].terminator = Terminator::Branch(BlockId(3));
        f.blocks[2].terminator = Terminator::Branch(BlockId(3));
        f.blocks[2]
            .instructions
            .push((ValueId(4), Instruction::Const(Constant::Null), Type::Ref));
        f.blocks
            .push(block(3, vec![], Terminator::Return(Some(val(4)))));
        assert!(problems(f)[0].contains("v4 does not dominate use in b3"));
        // Used before its definition in the same block.
        let mut f = checked_call();
        f.blocks[2].instructions.insert(0, v);
        f.blocks[2].instructions[0].0 = ValueId(5);
        f.blocks[2].instructions[0].1 = Instruction::SetField {
            object: val(6),
            index: 0,
            value: val(1),
        };
        f.blocks[2]
            .instructions
            .push((ValueId(6), Instruction::Const(Constant::Null), Type::Ref));
        assert!(problems(f)[0].contains("v6 does not dominate use in b2"));
    }

    #[test]
    fn a_call_must_match_the_parameters_of_its_target() {
        let mut m = Module::new();
        let mut caller = checked_call();
        caller.blocks[0].instructions[0].1 = Instruction::CallStatic {
            symbol: "g".into(),
            args: vec![val(0)],
            ret_ty: Type::Ref,
        };
        m.functions.push(caller);
        let mut g = function(
            &[Type::F64],
            Type::Ref,
            vec![block(
                0,
                vec![],
                Terminator::Throw(Operand::Constant(Constant::Null)),
            )],
        );
        g.symbol = "g".into();
        m.functions.push(g);
        assert!(
            verify(&m)[0].contains("argument is Val(ValueId(0)) (Some(Ref)), expected Is(F64)")
        );
        m.functions[1].params.clear();
        assert!(verify(&m)[0].contains("call of @g as"));
        let mut f = checked_call();
        f.blocks[0].instructions[1].1 = Instruction::CallRuntime {
            name: "dartforge_equal".into(),
            args: vec![(val(0), Type::I64)],
            ret_ty: Type::I1,
        };
        assert!(
            (problems(f).iter())
                .any(|p| p.contains("call of @dartforge_equal as ([\"i64\"], \"i1\")"))
        );
    }
}
