//! The values that live through a long function, kept in its frame.
//!
//! LLVM joins and assigns registers by the whole life of each value, and does
//! much of it again each time a life changes. In a function with thousands of
//! blocks where a value goes from one end to the other (a list read by each of a
//! thousand loops, the sum they add to, a thousand variables used at the end),
//! that grows with the square of the function: minutes for a source that the
//! official compiler takes two seconds for.
//!
//! So the text of a long function is seen as parts of [`STEP`] blocks. What one
//! part computes and another uses is stored once, where it is computed, and
//! loaded where it is used:
//! * out of the loops, once in each block that uses it;
//! * for a loop (with those inside it), once in the block that enters it.
//!
//! No loop loads or stores for this, so its code does not change, and what both
//! sides of a part boundary keep in registers is next to nothing already: calls
//! are everywhere in such a function. Values computed in a loop stay as they are,
//! as well as the use of any value in a loop with more than one way in.
//!
//! What the collector and the counts see does not change. The roots and the
//! retains were decided before, on the HIR: a reference has its slot for as long as
//! it is used, and the array has a copy of its bits, good because objects do not
//! move. Two things are left alone:
//! * an address into an object, and any other value that the HIR does not have
//!   (`kept` of [`through_frame`]): nothing says for how long it is good;
//! * every function when the roots come from stack maps, which LLVM makes from what
//!   lives in registers at each call: it does not see the array.
//!
//! A value is stored where it is computed, so a handler that it reaches, from any
//! part, has it stored. The result of a call with a handler is stored where the
//! call goes when it returns.

use crate::optimize::cfg::{NONE, dominators};
use rustc_hash::FxHashMap;
use std::fmt::Write;
use std::ops::Range;

/// How many blocks a part has.
const STEP: usize = 400;

/// The array with the values, in the frame.
const ARRAY: &str = "%df.long";

/// Gives the address of the array away, or LLVM would make values of it again: any
/// call may write to it, as far as it knows. It has no code.
pub(crate) const ESCAPE: &str =
    "call void asm sideeffect \"\", \"r\"(ptr %df.long) nounwind willreturn \"gc-leaf-function\"";

/// How many blocks each part of a function has: [`STEP`], or what
/// `DARTFORGE_LONG_LIVES` says (for tests; 0 turns this off).
pub(super) fn step() -> Option<usize> {
    match std::env::var("DARTFORGE_LONG_LIVES") {
        Ok(n) => n.parse().ok().filter(|n| *n > 0),
        Err(_) => Some(STEP),
    }
}

/// A block of the text: its name and its instructions, each one with all of its
/// lines.
struct Block<'t> {
    name: &'t str,
    /// The line with the name; none at the start of a function without it.
    label: &'t str,
    code: Vec<&'t str>,
}

/// Where a value is used: in an instruction, or at the end of the block that a
/// `phi` takes it from.
#[derive(Clone, Copy)]
struct Use {
    block: usize,
    instruction: usize,
    from: Option<usize>,
}

struct Value<'t> {
    name: &'t str,
    /// The block and the instruction; no instruction for a parameter.
    block: usize,
    instruction: Option<usize>,
    /// `i64` or `double`; the others stay in registers.
    ty: Option<&'t str>,
    /// Computed from constants only.
    constant: bool,
    uses: Vec<Use>,
}

/// The graph of the blocks of a function.
struct Graph {
    /// The loop of each block, without regard to those inside it.
    around: Vec<Option<usize>>,
    /// For each loop, the block that enters it, when there is only one and it is in
    /// no other loop.
    entry: Vec<Option<usize>>,
    /// The part of each block, [`NONE`] for one that nothing reaches.
    part: Vec<usize>,
    /// The part where what a `phi` takes at the end of each block is used: the
    /// next one for the last block of a part, or the `phi`s would join the values
    /// of both.
    end: Vec<usize>,
    /// For a block that ends in an `invoke`, the one that it returns to, when nothing
    /// else goes there.
    returns: Vec<Option<usize>>,
}

/// The function `text` (from its `define` to the brace that ends it) with what
/// lives through its parts of `step` blocks in the frame; `None` when it has
/// nothing to change. Only the values whose names `kept` takes go to the frame. Also
/// gives the bytes of the array.
pub(super) fn through_frame(
    text: &str,
    step: usize,
    kept: &dyn Fn(&str) -> bool,
) -> Option<(String, usize)> {
    let start = match text.starts_with("define ") {
        true => 0,
        false => text.find("\ndefine ")? + 1,
    };
    let body = start + text[start..].find('\n')? + 1;
    let end = body + text[body..].find("\n}\n")? + 1;
    // No name that the scan does not understand.
    if text[body..end].contains("%\"") {
        return None;
    }
    let blocks = blocks(&text[body..end])?;
    let index: FxHashMap<&str, usize> = (blocks.iter().enumerate())
        .map(|(k, b)| (b.name, k))
        .collect();
    let graph = Graph::new(&blocks, &index, step)?;
    let signature = &text[start..body];
    let values = values(signature, &blocks, &index)?;
    let mut edits = Edits::default();
    let mut count = 0;
    for value in values.iter().filter(|v| kept(v.name)) {
        count += usize::from(edits.keep(value, count, &blocks, &graph));
    }
    (count > 0).then(|| {
        let mut out = String::with_capacity(text.len() + text.len() / 8);
        out.push_str(&text[..body]);
        edits.write(&mut out, &blocks, count);
        out.push_str(&text[end..]);
        (out, 8 * count)
    })
}

/// The blocks of the body of a function; `None` if one has no end.
fn blocks(body: &str) -> Option<Vec<Block<'_>>> {
    let mut found: Vec<Block<'_>> = Vec::new();
    // The `switch` in hand: where its lines start.
    let mut open: Option<usize> = None;
    let mut at = 0;
    for line in body.split_inclusive('\n') {
        let here = at;
        at += line.len();
        if let Some(from) = open {
            if line.trim_start().starts_with(']') {
                found.last_mut()?.code.push(&body[from..at]);
                open = None;
            }
            continue;
        }
        if !line.starts_with([' ', '\t', ';', '\n'])
            && let Some(name) = line.trim_end().strip_suffix(':')
        {
            found.push(Block {
                name,
                label: line,
                code: Vec::new(),
            });
            continue;
        }
        if found.is_empty() {
            found.push(Block {
                name: "0",
                label: "",
                code: Vec::new(),
            });
        }
        if line.trim_start().starts_with("switch ") && !line.contains(']') {
            open = Some(here);
            continue;
        }
        found.last_mut()?.code.push(line);
    }
    (open.is_none() && found.iter().all(|b| b.end().is_some())).then_some(found)
}

impl Block<'_> {
    /// The instruction that ends the block: only comments come after it.
    fn end(&self) -> Option<usize> {
        let last = self.code.iter().rposition(|i| !is_comment(i))?;
        let code = self.code[last].trim_start();
        let code = match defined(code) {
            Some((_, rest)) => rest,
            None => code,
        };
        [
            "br ",
            "ret ",
            "switch ",
            "unreachable",
            "invoke ",
            "resume ",
        ]
        .iter()
        .any(|t| code.starts_with(t))
        .then_some(last)
    }

    /// Where the `phi`s end, and the `landingpad` that has to come right after them.
    fn after_phis(&self) -> usize {
        let first = |i: &&str| {
            defined(i).is_some_and(|(_, code)| {
                code.starts_with("phi ") || code.starts_with("landingpad ")
            })
        };
        (self.code.iter().rposition(|i| first(&i))).map_or(0, |k| k + 1)
    }
}

fn is_comment(instruction: &str) -> bool {
    let code = instruction.trim_start();
    code.is_empty() || code.starts_with(';')
}

/// The name that `instruction` defines and the rest of it.
fn defined(instruction: &str) -> Option<(&str, &str)> {
    let rest = instruction.trim_start().strip_prefix('%')?;
    rest.split_once(" = ")
}

fn in_name(c: u8) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'$' | b'-')
}

/// The places of the names (after their `%`) in `text`.
fn names(text: &str) -> impl Iterator<Item = Range<usize>> + '_ {
    let bytes = text.as_bytes();
    let mut at = 0;
    std::iter::from_fn(move || {
        let start = at + bytes.get(at..)?.iter().position(|c| *c == b'%')? + 1;
        at = start + (bytes[start..].iter().take_while(|c| in_name(**c))).count();
        Some(start..at)
    })
}

/// The type of the result of `code`, when it is one that goes to the frame.
fn result_type(code: &str) -> Option<&'static str> {
    let (operation, mut rest) = code.split_once(' ')?;
    match operation {
        "zext" | "sext" | "ptrtoint" | "fptosi" | "sitofp" | "bitcast" => {
            rest = rest.split_once(" to ")?.1;
        }
        "select" => rest = rest.split_once(", ")?.1,
        "add" | "sub" | "mul" | "sdiv" | "srem" | "udiv" | "urem" | "and" | "or" | "xor"
        | "shl" | "ashr" | "lshr" | "load" | "phi" | "call" | "fadd" | "fsub" | "fmul" | "fdiv"
        | "frem" | "fneg" | "invoke" => {
            while let Some(next) = ["nsw ", "nuw ", "exact ", "atomic ", "noundef "]
                .iter()
                .find_map(|w| rest.strip_prefix(w))
            {
                rest = next;
            }
        }
        _ => return None,
    }
    (["i64", "double"].into_iter()).find(|t| {
        rest.strip_prefix(t)
            .is_some_and(|after| !after.starts_with(|c: char| c == '*' || in_name(c as u8)))
    })
}

/// The values of the function that `signature` starts, with their uses.
fn values<'t>(
    signature: &'t str,
    blocks: &[Block<'t>],
    index: &FxHashMap<&str, usize>,
) -> Option<Vec<Value<'t>>> {
    let mut found: Vec<Value<'t>> = Vec::new();
    let mut numbers: FxHashMap<&str, usize> = FxHashMap::default();
    for name in names(signature) {
        let ty = signature[..name.start - 1].trim_end();
        let ty = ["i64", "double"].into_iter().find(|t| ty.ends_with(t));
        numbers.insert(&signature[name.clone()], found.len());
        found.push(Value {
            name: &signature[name],
            block: 0,
            instruction: None,
            ty,
            constant: false,
            uses: Vec::new(),
        });
    }
    for (block, b) in blocks.iter().enumerate() {
        for (k, instruction) in b.code.iter().enumerate() {
            if let Some((name, code)) = defined(instruction) {
                numbers.insert(name, found.len());
                found.push(Value {
                    name,
                    block,
                    instruction: Some(k),
                    ty: result_type(code),
                    constant: !code.starts_with("call ")
                        && !code.starts_with("invoke ")
                        && names(code).next().is_none(),
                    uses: Vec::new(),
                });
            }
        }
    }
    for (block, b) in blocks.iter().enumerate() {
        for (instruction, text) in b.code.iter().enumerate() {
            if is_comment(text) {
                continue;
            }
            let code = defined(text).map_or(*text, |(_, code)| code);
            if !code.starts_with("phi ") {
                for name in names(code) {
                    if let Some(&v) = numbers.get(&code[name]) {
                        found[v].uses.push(Use {
                            block,
                            instruction,
                            from: None,
                        });
                    }
                }
                continue;
            }
            // `[ value, %block ]`: a constant has no name.
            for entry in code.split('[').skip(1) {
                let (value, from) = entry.split_once(", %")?;
                let from = &from[..from.bytes().take_while(|c| in_name(*c)).count()];
                let from = Some(*index.get(from)?);
                if let Some(name) = value.trim().strip_prefix('%')
                    && let Some(&v) = numbers.get(name)
                {
                    found[v].uses.push(Use {
                        block,
                        instruction,
                        from,
                    });
                }
            }
        }
    }
    Some(found)
}

impl Graph {
    fn new(blocks: &[Block<'_>], index: &FxHashMap<&str, usize>, step: usize) -> Option<Graph> {
        let n = blocks.len();
        let mut to: Vec<Vec<usize>> = Vec::with_capacity(n);
        let mut from: Vec<Vec<usize>> = vec![Vec::new(); n];
        for (b, block) in blocks.iter().enumerate() {
            let end = block.code[block.end()?];
            let mut next = Vec::new();
            for label in end.split("label %").skip(1) {
                let name = &label[..label.bytes().take_while(|c| in_name(*c)).count()];
                let s = *index.get(name)?;
                if !next.contains(&s) {
                    next.push(s);
                    from[s].push(b);
                }
            }
            to.push(next);
        }
        let (around, size) = components(&to);
        // The components come from the last one to the first: in this order each
        // block comes after those that go to it, and a loop is not parted.
        let in_loop = |b: usize| size[around[b]] > 1 || to[b].contains(&b);
        let (parent, post_order) = dominators(0..1, &to, &from);
        let mut order: Vec<usize> = post_order.iter().rev().copied().collect();
        order.sort_by_key(|b| std::cmp::Reverse(around[*b]));
        let mut under = vec![1_usize; n];
        for &b in &post_order {
            if parent[b] != NONE {
                under[parent[b]] += under[b];
            }
        }
        let mut part = vec![NONE; n];
        let mut end = part.clone();
        let (mut current, mut last) = (0, 0);
        for (k, &b) in order.iter().enumerate() {
            part[b] = current;
            // A part ends where the paths are together again: most of what comes
            // next goes through this block.
            if k - last >= step && !in_loop(b) && 2 * under[b] >= order.len() - k {
                current += 1;
                last = k;
            }
            end[b] = current;
        }
        if current == 0 {
            return None;
        }
        // Each loop and the blocks that enter it.
        let mut entry: Vec<Option<(usize, usize)>> = vec![None; size.len()];
        let mut several = vec![false; size.len()];
        for b in (0..n).filter(|b| in_loop(*b)) {
            for &p in from[b].iter().filter(|p| around[**p] != around[b]) {
                let way = (p, b);
                several[around[b]] |= entry[around[b]].is_some_and(|known| known != way);
                entry[around[b]] = Some(way);
            }
        }
        Some(Graph {
            part,
            end,
            returns: (blocks.iter())
                .map(|b| {
                    let (_, to) = b.code[b.end()?].split_once(" to label %")?;
                    let name = &to[..to.bytes().take_while(|c| in_name(*c)).count()];
                    (index.get(name).copied()).filter(|s| from[*s].len() == 1)
                })
                .collect(),
            entry: (entry.into_iter().zip(several))
                .map(|(way, several)| way.filter(|(p, _)| !several && !in_loop(*p)))
                .map(|way| way.map(|(p, _)| p))
                .collect(),
            around: (0..n).map(|b| in_loop(b).then_some(around[b])).collect(),
        })
    }
}

/// The strongly connected component of each block, and how many blocks each one
/// has (Tarjan): a component has a greater number than those it goes to.
fn components(to: &[Vec<usize>]) -> (Vec<usize>, Vec<usize>) {
    let n = to.len();
    let mut number = vec![NONE; n];
    let mut low = vec![0; n];
    let mut of = vec![NONE; n];
    let mut size = Vec::new();
    let mut open = Vec::new();
    let mut next = 0;
    for root in 0..n {
        if number[root] != NONE {
            continue;
        }
        let mut way = vec![(root, 0_usize)];
        while let Some((b, k)) = way.pop() {
            match k.checked_sub(1).map(|k| to[b][k]) {
                None => {
                    number[b] = next;
                    low[b] = next;
                    next += 1;
                    open.push(b);
                }
                // One whose component is known has none of this way.
                Some(s) if of[s] == NONE => low[b] = low[b].min(low[s]),
                Some(_) => {}
            }
            if let Some(&s) = to[b].get(k) {
                way.push((b, k + 1));
                if number[s] == NONE {
                    way.push((s, 0));
                }
            } else if low[b] == number[b] {
                let from = open.iter().rposition(|x| *x == b).expect("it is open");
                for x in open.drain(from..) {
                    of[x] = size.len();
                }
                size.push(0);
            }
        }
    }
    for c in &of {
        size[*c] += 1;
    }
    (of, size)
}

/// What changes in the text of a function.
#[derive(Default)]
struct Edits {
    /// Code before and after an instruction.
    before: FxHashMap<(usize, usize), String>,
    after: FxHashMap<(usize, usize), String>,
    /// Code at the start of the function: the stores of the parameters.
    first: String,
    /// Code at the start of a block: the stores of what the `invoke` before it gave.
    start: FxHashMap<usize, String>,
    /// The new names of values in an instruction, for a `phi` with the block
    /// they come from.
    names: FxHashMap<(usize, usize), Vec<(String, String, Option<usize>)>>,
    loads: usize,
}

impl Edits {
    /// Keeps `value` in the place `slot` of the array, if another part uses it.
    fn keep(&mut self, value: &Value, slot: usize, blocks: &[Block<'_>], graph: &Graph) -> bool {
        let Some(ty) = value.ty else {
            return false;
        };
        let part = graph.part[value.block];
        if value.constant || part == NONE || graph.around[value.block].is_some() {
            return false;
        }
        // What an `invoke` gives is there only after it, where it returns.
        let at_end = value.instruction.is_some() && value.instruction == blocks[value.block].end();
        let stored = match graph.returns[value.block] {
            _ if !at_end => value.block,
            Some(block) => block,
            None => return false,
        };
        // Each use in another part, with the block and the loop where it is.
        let far = |u: &&Use| {
            if at_end && u.from == Some(value.block) {
                return false;
            }
            let at = match u.from {
                Some(from) => graph.end[from],
                None => graph.part[u.block],
            };
            at != NONE && at != part
        };
        // Where each block that uses it has the load: before its first use.
        let mut loads: FxHashMap<(usize, usize), String> = FxHashMap::default();
        let mut first: FxHashMap<usize, usize> = FxHashMap::default();
        for u in value.uses.iter().filter(far) {
            let (block, at) = match u.from {
                Some(from) => (from, blocks[from].end().expect("checked")),
                None => (u.block, u.instruction),
            };
            let known = first.entry(block).or_insert(at);
            *known = at.min(*known);
        }
        for u in value.uses.iter().filter(far) {
            let at = u.from.unwrap_or(u.block);
            let place = match graph.around[at] {
                None => (at, first[&at]),
                Some(l) => match graph.entry[l] {
                    Some(enters) => (enters, blocks[enters].end().expect("checked")),
                    None => continue,
                },
            };
            let name = loads.entry(place).or_insert_with(|| {
                let n = self.loads;
                self.loads += 1;
                let code = self.before.entry(place).or_default();
                // With no call since the store, LLVM would take the value itself.
                let kind = if place.0 == stored { "volatile " } else { "" };
                writeln!(
                    code,
                    "  {ARRAY}.p{n} = getelementptr inbounds i64, ptr {ARRAY}, i64 {slot}\n  \
                     {ARRAY}.{n} = load {kind}{ty}, ptr {ARRAY}.p{n}, align 8"
                )
                .unwrap();
                format!("{}.{n}", &ARRAY[1..])
            });
            (self.names.entry((u.block, u.instruction)).or_default()).push((
                value.name.to_string(),
                name.clone(),
                u.from,
            ));
        }
        if loads.is_empty() {
            return false;
        }
        let code = match value.instruction {
            None => &mut self.first,
            Some(_) if at_end => self.start.entry(stored).or_default(),
            Some(k) => {
                let k = k.max((blocks[value.block].after_phis()).saturating_sub(1));
                self.after.entry((value.block, k)).or_default()
            }
        };
        writeln!(code, "  {ARRAY}.s{slot} = getelementptr inbounds i64, ptr {ARRAY}, i64 {slot}\n  store {ty} %{}, ptr {ARRAY}.s{slot}, align 8", value.name).unwrap();
        true
    }

    fn write(&self, out: &mut String, blocks: &[Block<'_>], count: usize) {
        for (b, block) in blocks.iter().enumerate() {
            out.push_str(block.label);
            if b == 0 {
                writeln!(
                    out,
                    "  {ARRAY} = alloca [{count} x i64], align 8\n  {ESCAPE}"
                )
                .unwrap();
                out.push_str(&self.first);
            }
            let begins = self.start.get(&b).map(|code| (block.after_phis(), code));
            for (k, instruction) in block.code.iter().enumerate() {
                if let Some((_, code)) = begins.filter(|(at, _)| *at == k) {
                    out.push_str(code);
                }
                if let Some(code) = self.before.get(&(b, k)) {
                    out.push_str(code);
                }
                match self.names.get(&(b, k)) {
                    None => out.push_str(instruction),
                    Some(new) => rename(out, instruction, new, blocks),
                }
                if let Some(code) = self.after.get(&(b, k)) {
                    out.push_str(code);
                }
            }
        }
    }
}

/// `instruction` with other names for the values of `new`.
fn rename(
    out: &mut String,
    instruction: &str,
    new: &[(String, String, Option<usize>)],
    blocks: &[Block<'_>],
) {
    let code = defined(instruction).map_or(0, |(_, code)| instruction.len() - code.len());
    let mut done = 0;
    for name in names(&instruction[code..]) {
        let name = name.start + code..name.end + code;
        let rest = &instruction[name.end..];
        let other = new.iter().find(|(old, _, from)| {
            *old == instruction[name.clone()]
                && from.is_none_or(|from| {
                    (rest
                        .strip_prefix(", %")
                        .and_then(|r| r.strip_prefix(blocks[from].name)))
                    .is_some_and(|r| !r.starts_with(|c: char| in_name(c as u8)))
                })
        });
        if let Some((_, other, _)) = other {
            out.push_str(&instruction[done..name.start]);
            out.push_str(other);
            done = name.end;
        }
    }
    out.push_str(&instruction[done..]);
}

#[cfg(test)]
mod tests;
