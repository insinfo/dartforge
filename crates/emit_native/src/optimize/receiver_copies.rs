//! Copies of a body per class of its receiver, for the entries of the method tables.
//!
//! A mixin (or an abstract superclass) is compiled once: where its body reads a field
//! or calls a member of `this`, the lowering asks the class of `this` and switches over
//! the classes that answer differently. An entry of the method table of class `k`,
//! however, runs only for objects whose class is exactly `k`: the runtime finds it by
//! the class in the header. In that entry, and in what it calls with the same first
//! argument, each of those switches has one possible arm.
//!
//! The pass gives such an entry its own copy with the arm chosen. Why it is correct:
//!
//! - the receiver is the first argument of the adapter, an SSA parameter nobody writes;
//!   a `CallStatic` that passes that same value on runs its callee for the same object;
//! - the class of an object does not change, and the image is fixed: a module that a
//!   reload may replace is refused (`arc_fixed_ancestry`);
//! - only the table entries and the copies call a copy. Every other caller (`super`,
//!   tear-offs, closures, a receiver of unknown class) keeps the original body.
//!
//! Classes whose switches choose the same arms, here and in the callees, share a copy.
//! The original of a body nobody else calls leaves at the link.

use super::operands::{operands, replace, terminator_operands};
use super::simplify;
use crate::hir::*;
use std::collections::{BTreeMap, HashMap, HashSet};

/// The largest body copied, in HIR instructions.
const LARGEST_BODY: usize = 1024;
/// A body with more different copies than this keeps only the original.
const MOST_COPIES: usize = 8;

/// What the pass needs to know about a function: where it asks the class of its first
/// parameter and which functions it hands that parameter to.
struct Body {
    /// The SSA value of each question `dartforge_value_class(receiver)`.
    questions: HashSet<ValueId>,
    /// A question used by something other than a `Switch`: no two classes share the copy.
    exact: bool,
    /// The successors of each block.
    successors: Vec<Vec<usize>>,
    /// The blocks that end in a switch over a question.
    switches: HashMap<usize, (HashMap<i64, usize>, usize)>,
    /// Block and callee of each call whose first argument is the receiver.
    calls: Vec<(usize, usize)>,
    size: usize,
}

impl Body {
    fn new(function: &Function, index: &HashMap<&str, Option<usize>>) -> Option<Body> {
        let &(receiver, _, Type::Ref) = function.params.first()? else {
            return None;
        };
        let position: HashMap<BlockId, usize> = function
            .blocks
            .iter()
            .enumerate()
            .map(|(i, b)| (b.id, i))
            .collect();
        if position.len() != function.blocks.len() || function.blocks.first()?.id != BlockId(0) {
            return None;
        }
        let mut body = Body {
            questions: HashSet::new(),
            exact: false,
            successors: Vec::new(),
            switches: HashMap::new(),
            calls: Vec::new(),
            size: 0,
        };
        for (i, block) in function.blocks.iter().enumerate() {
            body.size += block.instructions.len() + 1;
            for (value, instruction, _) in &block.instructions {
                if is_question(instruction, receiver) {
                    body.questions.insert(*value);
                }
                if let Instruction::CallStatic { symbol, args, .. } = instruction
                    && args.first() == Some(&Operand::Val(receiver))
                    && let Some(&Some(callee)) = index.get(symbol.as_str())
                {
                    body.calls.push((i, callee));
                }
            }
        }
        for (i, block) in function.blocks.iter().enumerate() {
            let mut used = |operand: &Operand| {
                body.exact |= matches!(operand, Operand::Val(v) if body.questions.contains(v));
            };
            for (_, instruction, _) in &block.instructions {
                operands(instruction, &mut used);
            }
            let targets: Option<Vec<usize>> = super::cfg::successors(&block.terminator)
                .iter()
                .map(|b| position.get(b).copied())
                .collect();
            body.successors.push(targets?);
            match &block.terminator {
                Terminator::Switch {
                    val: Operand::Val(v),
                    default,
                    cases,
                } if body.questions.contains(v) => {
                    let mut by_class = HashMap::new();
                    for (class, target) in cases {
                        // The first case that matches decides.
                        by_class.entry(*class).or_insert(position[target]);
                    }
                    body.switches.insert(i, (by_class, position[default]));
                }
                other => terminator_operands(other, &mut used),
            }
        }
        Some(body)
    }

    /// The arm of each switch and the callees that receive an object of `class`, in the
    /// order of the walk from the entry.
    fn walk(&self, class: u32) -> (Vec<usize>, Vec<usize>) {
        let mut arms = Vec::new();
        let mut seen = vec![false; self.successors.len()];
        let mut pending = vec![0];
        while let Some(block) = pending.pop() {
            if std::mem::replace(&mut seen[block], true) {
                continue;
            }
            if let Some((cases, default)) = self.switches.get(&block) {
                let arm = *cases.get(&i64::from(class)).unwrap_or(default);
                arms.push(arm);
                pending.push(arm);
            } else {
                pending.extend(&self.successors[block]);
            }
        }
        let mut callees: Vec<usize> = self
            .calls
            .iter()
            .filter(|(block, _)| seen[*block])
            .map(|(_, callee)| *callee)
            .collect();
        callees.sort_unstable();
        callees.dedup();
        (arms, callees)
    }
}

fn is_question(instruction: &Instruction, receiver: ValueId) -> bool {
    matches!(
        instruction,
        Instruction::CallRuntime { name, args, ret_ty: Type::I64 }
        | Instruction::DeclaredFieldCall { name, args, ret_ty: Type::I64, .. }
            if name == "dartforge_value_class"
                && matches!(args.as_slice(), [(Operand::Val(v), Type::Ref)] if *v == receiver)
    )
}

/// The copies to make: per function, the class each class shares its copy with.
type Plan = BTreeMap<usize, BTreeMap<u32, u32>>;

/// Gives the entries of the method tables the copies of their classes. Returns how many
/// functions it added.
pub(super) fn rewrite(module: &mut Module) -> usize {
    if !module.arc_fixed_ancestry
        || module.dwarf
        || module.arc_aot_ports.is_some()
        || std::env::var("DARTFORGE_NO_RECEIVER_COPIES").as_deref() == Ok("1")
    {
        return 0;
    }
    let plan = plan(module);
    if plan.is_empty() {
        return 0;
    }
    make(module, &plan)
}

fn plan(module: &Module) -> Plan {
    let mut index: HashMap<&str, Option<usize>> = HashMap::new();
    for (i, f) in module.functions.iter().enumerate() {
        index
            .entry(f.symbol.as_str())
            .and_modify(|e| *e = None)
            .or_insert(Some(i));
    }
    // A frame of an `async` body is certified by the symbol of the function that
    // allocates it, and a body with a diagnostic is only a warning at run time.
    let refused: HashSet<&str> = module
        .async_frame_layouts
        .iter()
        .map(|(owner, ..)| owner.as_str())
        .chain(
            module
                .source_errors
                .iter()
                .filter(|(_, errors)| !errors.is_empty())
                .map(|(symbol, _)| symbol.as_str()),
        )
        .collect();
    let bodies: Vec<Option<Body>> = module
        .functions
        .iter()
        .map(|f| {
            if refused.contains(f.symbol.as_str())
                || module.inline_policies.get(&f.symbol) == Some(&InlinePolicy::Never)
            {
                return None;
            }
            Body::new(f, &index).filter(|b| b.size <= LARGEST_BODY)
        })
        .collect();
    let entries: Vec<(u32, usize)> = module
        .method_tables
        .iter()
        .filter(|(class, ..)| i64::from(*class) >= dartforge_runtime::layout::FIRST_FREE_CID)
        .flat_map(|(class, _, pairs)| {
            let index = &index;
            pairs
                .iter()
                .filter_map(move |(_, symbol)| Some((*class, (*index.get(symbol.as_str())?)?)))
        })
        .collect();
    let mut dropped: HashSet<usize> = HashSet::new();
    loop {
        let plan = groups(&bodies, &entries, &dropped);
        let before = dropped.len();
        dropped.extend(
            plan.iter()
                .filter(|(_, classes)| classes.values().collect::<HashSet<_>>().len() > MOST_COPIES)
                .map(|(f, _)| *f),
        );
        if dropped.len() == before {
            return plan;
        }
    }
}

fn groups(bodies: &[Option<Body>], entries: &[(u32, usize)], dropped: &HashSet<usize>) -> Plan {
    let body = |f: usize| bodies[f].as_ref().filter(|_| !dropped.contains(&f));
    // Worth a copy: a switch over the class of the receiver, or a callee worth one.
    let mut callers: Vec<Vec<usize>> = vec![Vec::new(); bodies.len()];
    let mut worth = vec![false; bodies.len()];
    let mut pending = Vec::new();
    for f in 0..bodies.len() {
        if let Some(b) = body(f) {
            for (_, callee) in &b.calls {
                callers[*callee].push(f);
            }
            if !b.questions.is_empty() {
                worth[f] = true;
                pending.push(f);
            }
        }
    }
    while let Some(f) = pending.pop() {
        for &caller in &callers[f] {
            if !std::mem::replace(&mut worth[caller], true) {
                pending.push(caller);
            }
        }
    }
    // The bodies that run for each class, starting from its table.
    let mut decisions: BTreeMap<usize, BTreeMap<u32, (Vec<usize>, Vec<usize>)>> = BTreeMap::new();
    let mut pending: Vec<(u32, usize)> = entries.to_vec();
    while let Some((class, f)) = pending.pop() {
        if !worth[f] || decisions.get(&f).is_some_and(|c| c.contains_key(&class)) {
            continue;
        }
        let Some(b) = body(f) else { continue };
        let (arms, mut callees) = b.walk(class);
        callees.retain(|c| worth[*c] && body(*c).is_some());
        pending.extend(callees.iter().map(|c| (class, *c)));
        decisions
            .entry(f)
            .or_default()
            .insert(class, (arms, callees));
    }
    // The coarsest partition in which the classes of a group choose the same arms and
    // hand the receiver to the same copies.
    let mut plan: Plan = decisions
        .iter()
        .map(|(f, classes)| {
            let first = *classes.keys().next().expect("a class");
            (*f, classes.keys().map(|c| (*c, first)).collect())
        })
        .collect();
    loop {
        let mut changed = false;
        let mut next = Plan::new();
        for (f, classes) in &decisions {
            let exact = bodies[*f].as_ref().is_some_and(|b| b.exact);
            let mut leaders: HashMap<_, u32> = HashMap::new();
            let mut group = BTreeMap::new();
            for (class, (arms, callees)) in classes {
                let copies: Vec<u32> = callees.iter().map(|c| plan[c][class]).collect();
                let key = (
                    plan[f][class],
                    arms,
                    callees,
                    copies,
                    exact.then_some(*class),
                );
                group.insert(*class, *leaders.entry(key).or_insert(*class));
            }
            changed |= group != plan[f];
            next.insert(*f, group);
        }
        plan = next;
        if !changed {
            return plan;
        }
    }
}

/// The symbol of the copy of `symbol` for the classes that share it with `leader`. The
/// table of a class is in one module, so no two modules make the same copy.
fn copy_symbol(symbol: &str, leader: u32) -> String {
    format!("{symbol}$of{leader}")
}

fn make(module: &mut Module, plan: &Plan) -> usize {
    let index: HashMap<String, usize> = module
        .functions
        .iter()
        .enumerate()
        .map(|(i, f)| (f.symbol.clone(), i))
        .collect();
    let mut copies = Vec::new();
    for (&f, classes) in plan {
        let original = &module.functions[f];
        let receiver = original.params[0].0;
        for (&class, _) in classes.iter().filter(|(class, leader)| class == leader) {
            let mut copy = original.clone();
            copy.symbol = copy_symbol(&original.symbol, class);
            let name = original.stack_trace_name();
            if let Some(debug) = &mut copy.debug_info {
                debug.user_name = Some(name);
            }
            let mut questions = HashSet::new();
            for block in &mut copy.blocks {
                block.instructions.retain(|(value, instruction, _)| {
                    let question = is_question(instruction, receiver);
                    if question {
                        questions.insert(*value);
                    }
                    !question
                });
            }
            replace(&mut copy, &|value| {
                questions
                    .contains(&value)
                    .then(|| Operand::Constant(Constant::Int(i64::from(class))))
            });
            loop {
                let mut changed = simplify::fold_constants(&mut copy);
                changed |= simplify::remove_unreachable(&mut copy);
                if !changed {
                    break;
                }
            }
            for (_, instruction, _) in copy.blocks.iter_mut().flat_map(|b| &mut b.instructions) {
                if let Instruction::CallStatic { symbol, args, .. } = instruction
                    && args.first() == Some(&Operand::Val(receiver))
                    && let Some(leader) = index
                        .get(symbol.as_str())
                        .and_then(|callee| plan.get(callee))
                        .and_then(|classes| classes.get(&class))
                {
                    *symbol = copy_symbol(symbol, *leader);
                }
            }
            copies.push((original.symbol.clone(), copy));
        }
    }
    let count = copies.len();
    if std::env::var("DARTFORGE_COPIES_REPORT").as_deref() == Ok("1") {
        for (original, copy) in &copies {
            let size: usize = copy.blocks.iter().map(|b| b.instructions.len() + 1).sum();
            eprintln!("[copy] {original} -> {} ({size})", copy.symbol);
        }
    }
    for (original, copy) in copies {
        copy_facts(module, &original, &copy.symbol);
        module.functions.push(copy);
    }
    for (class, _, pairs) in &mut module.method_tables {
        for (_, symbol) in pairs {
            if let Some(leader) = index
                .get(symbol.as_str())
                .and_then(|f| plan.get(f))
                .and_then(|classes| classes.get(class))
            {
                *symbol = copy_symbol(symbol, *leader);
            }
        }
    }
    count
}

/// What the module knows about `original` by its symbol also holds for the copy, which
/// keeps its parameters and SSA ids.
fn copy_facts(module: &mut Module, original: &str, copy: &str) {
    fn map<T: Clone>(facts: &mut HashMap<String, T>, original: &str, copy: &str) {
        if let Some(fact) = facts.get(original).cloned() {
            facts.insert(copy.to_string(), fact);
        }
    }
    fn set(facts: &mut HashSet<String>, original: &str, copy: &str) {
        if facts.contains(original) {
            facts.insert(copy.to_string());
        }
    }
    map(&mut module.inline_policies, original, copy);
    map(&mut module.dart_scalar_parameters, original, copy);
    map(&mut module.dart_rti_parameters, original, copy);
    map(&mut module.dart_vector_parameters, original, copy);
    map(&mut module.pruning_this_receivers, original, copy);
    map(&mut module.arc_sites, original, copy);
    set(&mut module.dart_ref_returns, original, copy);
    set(&mut module.arc_uniform_returns, original, copy);
    set(&mut module.arc_direct_local_functions, original, copy);
}

#[cfg(test)]
mod tests;
