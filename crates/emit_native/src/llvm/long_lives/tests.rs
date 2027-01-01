use super::*;
use std::collections::{BTreeMap, BTreeSet};

/// A generator of the same numbers each time.
fn random(mut state: u64) -> impl FnMut(usize) -> usize {
    move |n| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 33) as usize % n
    }
}

/// Which blocks each one dominates: those that nothing reaches without it.
fn dominated(to: &[Vec<usize>]) -> Vec<BTreeSet<usize>> {
    let reached = |but: usize| {
        let mut seen = BTreeSet::new();
        let mut pending = vec![0];
        while let Some(b) = pending.pop() {
            if b != but && seen.insert(b) {
                pending.extend(&to[b]);
            }
        }
        seen
    };
    let all = reached(NONE);
    (0..to.len())
        .map(|b| all.difference(&reached(b)).copied().collect())
        .collect()
}

/// The pass with every name.
fn in_parts(text: &str, step: usize) -> Option<String> {
    through_frame(text, step, &|_| true).map(|(text, _)| text)
}

/// A function of any graph where each use comes after the value. Some blocks end in
/// an `invoke`, whose result is there only where it returns.
fn function(next: &mut impl FnMut(usize) -> usize) -> String {
    let n = 2 + next(24);
    let near = |next: &mut dyn FnMut(usize) -> usize, b: usize| match next(6) {
        0 => 1 + next(n - 1),
        _ => (b + 1 + next(3)).min(n - 1),
    };
    let to: Vec<Vec<usize>> = (0..n)
        .map(|b| match next(8) {
            _ if b + 1 == n => Vec::new(),
            0 if b > 0 => Vec::new(),
            1 | 2 => vec![near(next, b)],
            3 => vec![near(next, b), near(next, b), near(next, b)],
            _ => vec![near(next, b), near(next, b)],
        })
        .collect();
    let under = dominated(&to);
    let mut from: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); n];
    for (b, next) in to.iter().enumerate() {
        next.iter().for_each(|s| drop(from[*s].insert(b)));
    }
    // What each block defines, in order: two or three `phi`s, then other values.
    let names: Vec<Vec<String>> = (0..n)
        .map(|b| (0..1 + next(4)).map(|k| format!("v{b}{k}")).collect())
        .collect();
    let phis: Vec<usize> = (0..n)
        .map(|b| {
            if b > 0 && !from[b].is_empty() {
                next(3).min(names[b].len())
            } else {
                0
            }
        })
        .collect();
    let invokes: Vec<bool> = (0..n)
        .map(|b| to[b].len() == 2 && to[b][0] != to[b][1] && next(2) == 0)
        .collect();
    // A value to read in block `b` after `k` of its own, or on the way `b` to `way`.
    let value = |next: &mut dyn FnMut(usize) -> usize, b: usize, k: usize, way: usize| {
        let mut all: Vec<&str> = vec!["v", "w", "7"];
        let results: Vec<String> = (0..n).map(|d| format!("r{d}")).collect();
        for d in (0..n).filter(|d| invokes[*d]) {
            let s = to[d][0];
            if d == b && s == way || from[s].len() == 1 && (s == b || under[s].contains(&b)) {
                all.push(&results[d]);
            }
        }
        for (d, names) in names.iter().enumerate() {
            let many = if d == b { k } else { names.len() };
            if d == b || under[d].contains(&b) {
                all.extend(names[..many].iter().map(|s| s.as_str()));
            }
        }
        let name = all[next(all.len())];
        match name {
            "7" => name.to_string(),
            _ => format!("%{name}"),
        }
    };
    let mut text = String::from("; f\ndefine i64 @f(i64 %v, ptr %ctx, i64 %w) nounwind {\n");
    for b in 0..n {
        writeln!(text, "b{b}:").unwrap();
        let pad = from[b].iter().any(|p| invokes[*p] && to[*p][1] == b);
        for (k, name) in names[b].iter().enumerate() {
            if k < phis[b] {
                let entries: Vec<String> = (from[b].iter())
                    .map(|p| format!("[ {}, %b{p} ]", value(next, *p, names[*p].len(), b)))
                    .collect();
                writeln!(text, "  %{name} = phi i64 {}", entries.join(", ")).unwrap();
                continue;
            }
            if k == phis[b] && pad {
                writeln!(text, "  %p{b} = landingpad {{ ptr, i32 }} cleanup").unwrap();
            }
            let (x, y) = (value(next, b, k, NONE), value(next, b, k, NONE));
            let code = match next(4) {
                0 => format!("call i64 @g(i64 {x}, i64 {y})"),
                1 => format!("load atomic i64, ptr %ctx monotonic, align 8 ; %{name}"),
                2 => format!("select i1 true, i64 {x}, i64 {y}"),
                _ => format!("add i64 {x}, {y}"),
            };
            writeln!(text, "  %{name} = {code}").unwrap();
        }
        if phis[b] == names[b].len() && pad {
            writeln!(text, "  %p{b} = landingpad {{ ptr, i32 }} cleanup").unwrap();
        }
        let x = value(next, b, names[b].len(), NONE);
        match &to[b][..] {
            [s, t] if invokes[b] => writeln!(
                text,
                "  %r{b} = invoke i64 @g(i64 {x}) to label %b{s} unwind label %b{t}"
            )
            .unwrap(),
            [] => writeln!(text, "  ret i64 {x}").unwrap(),
            [s] => writeln!(text, "  br label %b{s}").unwrap(),
            [s, t] => writeln!(
                text,
                "  br i1 true, label %b{s}, label %b{t}, !prof !{{i32 1}}"
            )
            .unwrap(),
            all => {
                writeln!(text, "  switch i64 {x}, label %b{} [", all[0]).unwrap();
                for (k, s) in all[1..].iter().enumerate() {
                    writeln!(text, "    i64 {k}, label %b{s}").unwrap();
                }
                writeln!(text, "  ]").unwrap();
            }
        }
    }
    text.push_str("}\n\n");
    text
}

/// What the text with the array has to do with the one before it: the same code,
/// each load after its store and before the uses of its name, all out of the
/// loops. Gives the number of loads.
fn check(before: &str, after: &str) -> usize {
    let body = |text: &str| {
        let at = text.find("{\n").unwrap() + 2;
        let end = text.find("\n}\n").unwrap() + 1;
        (at, end)
    };
    let (at, end) = body(after);
    let blocks = blocks(&after[at..end]).unwrap();
    let index: FxHashMap<&str, usize> = blocks
        .iter()
        .enumerate()
        .map(|(k, b)| (b.name, k))
        .collect();
    let values = values(&after[..at], &blocks, &index).unwrap();
    let to: Vec<Vec<usize>> = (blocks.iter())
        .map(|b| {
            let end = b.code[b.end().unwrap()];
            (end.split("label %b").skip(1))
                .map(|l| {
                    let digits = l.bytes().take_while(u8::is_ascii_digit).count();
                    index[format!("b{}", &l[..digits]).as_str()]
                })
                .collect()
        })
        .collect();
    let under = dominated(&to);
    for block in &blocks {
        let pad = (block.code.iter()).position(|c| c.contains(" = landingpad "));
        assert!(
            pad.is_none_or(|k| block.code[..k].iter().all(|c| c.contains(" = phi "))),
            "code before a landing pad: {after}"
        );
    }
    let turns = |b: usize| {
        let mut seen = BTreeSet::new();
        let mut pending = to[b].clone();
        while let Some(x) = pending.pop() {
            if seen.insert(x) {
                pending.extend(&to[x]);
            }
        }
        seen.contains(&b)
    };
    // The value and the store of each place of the array, and that of each load.
    let mut stored: BTreeMap<&str, (&str, (usize, usize))> = BTreeMap::new();
    let mut loaded: BTreeMap<&str, (&str, (usize, usize))> = BTreeMap::new();
    let mut place: BTreeMap<&str, &str> = BTreeMap::new();
    for (b, block) in blocks.iter().enumerate() {
        for (k, code) in block.code.iter().enumerate() {
            let words: Vec<&str> = code
                .split([' ', ',', '\n'])
                .filter(|w| !w.is_empty() && *w != "volatile")
                .collect();
            if words[0] == "store" && words[4].starts_with(ARRAY) {
                assert!(!turns(b), "a store in a loop: {after}");
                let known = stored.insert(place[words[4]], (words[2], (b, k)));
                assert!(known.is_none(), "{after}");
            } else if words[0].starts_with(ARRAY) && words[2] == "getelementptr" {
                place.insert(words[0], words[words.len() - 1]);
            } else if words[0].starts_with(ARRAY) && words[2] == "load" {
                assert!(!turns(b), "a load in a loop: {after}");
                loaded.insert(words[0], (place[words[5]], (b, k)));
            }
        }
    }
    let precedes = |a: (usize, usize), b: (usize, usize)| match a.0 == b.0 {
        true => a.1 < b.1,
        false => under[a.0].contains(&b.0),
    };
    // Each store comes after its value: that of an `invoke`, where it returns.
    for (name, at) in stored.values() {
        let v = (values.iter()).find(|v| v.name == &name[1..]).unwrap();
        let from = (v.block, v.instruction.unwrap_or(0));
        if v.instruction.is_some() && v.instruction == blocks[v.block].end() {
            let ways = to.iter().flatten().filter(|s| **s == at.0).count();
            assert!(at.0 == to[v.block][0] && ways == 1, "{after}");
        } else {
            assert!(v.instruction.is_none() || precedes(from, *at), "{after}");
        }
    }
    for (_, (slot, at)) in &loaded {
        assert!(
            precedes(stored[slot].1, *at),
            "load before its store: {after}"
        );
    }
    for v in &values {
        if let Some((_, at)) = loaded.get(format!("%{}", v.name).as_str()) {
            for u in &v.uses {
                let to = match u.from {
                    Some(from) => (from, usize::MAX),
                    None => (u.block, u.instruction),
                };
                assert!(precedes(*at, to), "use before its load: {after}");
            }
        }
    }
    // The old code, without the array.
    let mut old = String::new();
    for line in after.split_inclusive('\n') {
        let code = line.trim_start();
        let made = code.starts_with(ARRAY)
            || code.contains("\"r\"(ptr %df.long)")
            || code.starts_with("store ") && code.contains(ARRAY);
        if !made {
            let mut done = 0;
            for name in names(line) {
                if let Some((slot, _)) = loaded.get(&line[name.start - 1..name.end]) {
                    old.push_str(&line[done..name.start - 1]);
                    old.push_str(stored[slot].0);
                    done = name.end;
                }
            }
            old.push_str(&line[done..]);
        }
    }
    assert_eq!(old, before);
    loaded.len()
}

/// Any function keeps its meaning, in parts of any size.
#[test]
fn the_code_is_the_same_but_for_where_the_values_are() {
    let mut next = random(0x9e37_79b9_7f4a_7c15);
    let (mut changed, mut loads, mut results, mut fewer) = (0, 0, 0, 0);
    for _ in 0..20_000 {
        let text = function(&mut next);
        let step = 1 + next(6);
        if let Some((after, bytes)) = through_frame(&text, step, &|_| true) {
            changed += 1;
            loads += check(&text, &after);
            let places = after.matches("  store ").count();
            assert_eq!(bytes, 8 * places);
            assert!(after.contains(&format!("alloca [{places} x i64]")));
            results += usize::from(after.contains("  store i64 %r"));
            // The same text each time.
            assert_eq!(in_parts(&text, step), Some(after));
        }
        // What is not for the frame is not there.
        if let Some((after, _)) = through_frame(&text, step, &|name| !name.ends_with('1')) {
            check(&text, &after);
            let stores = after.lines().filter(|l| l.starts_with("  store "));
            for line in stores {
                let name = line.split([' ', ',']).nth(4).unwrap();
                assert!(!name.ends_with('1'), "{line}");
            }
            fewer += 1;
        }
    }
    assert!(changed > 5_000 && loads > 20_000, "{changed} {loads}");
    assert!(results > 500 && fewer > 4_000, "{results} {fewer}");
}

/// `n` loops one after the other that read `%v` and add to the same sum, which
/// begins as a parameter, with a way around each loop.
fn loops(n: usize) -> String {
    let mut text = String::from("define i64 @f(i64 %v, i64 %s0) {\nentry:\n  br label %a0\n");
    for k in 0..n {
        let before = if k == 0 { "s0".into() } else { format!("s{k}") };
        write!(
            text,
            "a{k}:\n  %c{k} = call i1 @c(i64 %v)\n  br i1 %c{k}, label %h{k}, label %x{k}\n\
             h{k}:\n  %i{k} = phi i64 [ 0, %a{k} ], [ %j{k}, %b{k} ]\n  \
             %t{k} = phi i64 [ %{before}, %a{k} ], [ %u{k}, %b{k} ]\n  \
             %d{k} = icmp slt i64 %i{k}, 9\n  br i1 %d{k}, label %b{k}, label %x{k}\n\
             b{k}:\n  %e{k} = call i64 @g(i64 %v, i64 %i{k})\n  %u{k} = add i64 %t{k}, %e{k}\n  \
             %j{k} = add i64 %i{k}, 1\n  br label %h{k}\n\
             x{k}:\n  %s{} = phi i64 [ %{before}, %a{k} ], [ %t{k}, %h{k} ]\n  br label %a{}\n",
            k + 1,
            k + 1
        )
        .unwrap();
    }
    writeln!(text, "a{n}:\n  ret i64 %s{n}\n}}\n").unwrap();
    text
}

/// How many blocks the longest life goes through, joining the values that a `phi`
/// joins.
fn longest(text: &str) -> usize {
    let at = text.find("{\n").unwrap() + 2;
    let blocks = blocks(&text[at..text.find("\n}\n").unwrap() + 1]).unwrap();
    let index: FxHashMap<&str, usize> = blocks
        .iter()
        .enumerate()
        .map(|(k, b)| (b.name, k))
        .collect();
    let values = values(&text[..at], &blocks, &index).unwrap();
    let number: BTreeMap<&str, usize> = values
        .iter()
        .enumerate()
        .map(|(k, v)| (v.name, k))
        .collect();
    let mut of: Vec<usize> = (0..values.len()).collect();
    fn first(of: &[usize], mut v: usize) -> usize {
        while of[v] != v {
            v = of[v];
        }
        v
    }
    for (k, v) in values.iter().enumerate() {
        for u in v.uses.iter().filter(|u| u.from.is_some()) {
            let phi = number[defined(blocks[u.block].code[u.instruction]).unwrap().0];
            let (a, b) = (first(&of, k), first(&of, phi));
            of[a.max(b)] = a.min(b);
        }
    }
    let mut span: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
    // The array itself is a place of the frame, in no register.
    for (k, v) in values
        .iter()
        .enumerate()
        .filter(|(_, v)| v.name != &ARRAY[1..])
    {
        let last = (v.uses.iter().map(|u| u.from.unwrap_or(u.block)))
            .max()
            .unwrap_or(v.block);
        let all = span.entry(first(&of, k)).or_insert((v.block, last));
        *all = (all.0.min(v.block), all.1.max(last));
    }
    span.values().map(|(a, b)| b - a).max().unwrap()
}

/// The list that all the loops read and the sum they make live no longer in a
/// longer function.
#[test]
fn no_life_goes_through_the_whole_function() {
    for n in [1_000, 4_000] {
        let text = loops(n);
        assert!(longest(&text) >= 4 * n, "{}", longest(&text));
        let after = in_parts(&text, STEP).unwrap();
        assert!(longest(&after) <= STEP + 8, "{}", longest(&after));
        // At most one load for each loop, and the sum at each part.
        let loads = after.matches(" = load ").count();
        assert!((n..n + n / 50).contains(&loads) || loads < n + n, "{loads}");
    }
}

/// A short function, one in a single loop and one with names that the scan does
/// not know stay as they are.
#[test]
fn what_has_no_parts_does_not_change() {
    assert_eq!(in_parts(&loops(90), STEP), None);
    let around = loops(200)
        .replace(
            "  ret i64 %s200",
            "  br i1 %c0, label %a0, label %z\nz:\n  ret i64 0",
        )
        .replace(
            "a0:\n",
            "a0:\n  %z0 = phi i64 [ 0, %entry ], [ 1, %a200 ]\n",
        );
    assert_eq!(in_parts(&around, STEP), None);
    assert!(in_parts(&loops(200), STEP).is_some());
    assert_eq!(in_parts(&loops(200).replace("%c7", "%\"c 7\""), STEP), None);
}
