#!/usr/bin/env python3
"""Does `fuzz-js-ssa.py` see a defect of the SSA pipeline?

Copies the sources to DIR/tree, puts in the defects below, each behind
`MUTANT=n`, builds, and runs COUNT random programs with each one. Every defect
must fail at least one program, and none (0) must not. A defect whose text is no
longer in the source stops here: write it again for the new text, or it no longer
measures anything.

  mutate-js-ssa.py --out DIR [--count N] [--seed N] [--jobs N] [--only 0,3,12] [--no-verify]

With --no-verify the verifier of the graph is off: only what the programs print
tells a defect.
"""

import argparse
import os
import re
import shutil
import subprocess
import sys

DEFECTS = {
    0: "none",
    1: "the arms of an `if` written without a block",
    2: "a loop does not forget what its iterations write",
    3: "a read moved past a write",
    4: "the values of a join assigned one at a time",
    5: "a `finally` runs without forgetting the memory",
    6: "a variable of a `try` kept as a value",
    7: "a call writes nothing",
    8: "`==` as `===` with `null` and `undefined`",
    9: "an operation that throws removed when unused",
    10: "a value with effects written where it is used",
    11: "a `catch` or `finally` sees the memory before the `try`",
    12: "a field written through a class with no common subtype",
    13: "a field without initializer is never `null`",
    14: "the superclass of an enum",
    15: "a check of the receiver written after the arguments",
    16: "a structure that is an expression written again",
    17: "a read does not depend on the test of its receiver",
    18: "a value that is not computed stays in the memory",
    19: "a text that starts with a quote taken for a string",
}
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def mutate(crates):
    def sub(f, a, b, n=1):
        with open(os.path.join(crates, f), encoding="utf-8") as file:
            s = file.read()
        if s.count(a) != n:
            sys.exit(f"{f}: {s.count(a)} of {n} times: {a}")
        with open(os.path.join(crates, f), "w", encoding="utf-8", newline="\n") as file:
            file.write(s.replace(a, b))

    g='emit_js/src/ssa/generate.rs'; o='js_ir/src/opt.rs'; b='js_ir/src/build.rs'; a='js_ir/src/assemble.rs'; f='emit_js/src/ssa/fields.rs'; e='emit_js/src/expr.rs'
    sub('js_ir/src/lib.rs','pub mod assemble;','''pub fn mutant(n: u32) -> bool {
    static M: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *M.get_or_init(|| std::env::var("MUTANT").ok().and_then(|v| v.parse().ok()).unwrap_or(0)) == n
}
pub mod assemble;''')
    sub(g,'!e.has_side_effects() && !e.depends_on_something()','!e.has_side_effects() && (dartforge_js_ir::mutant(3) || !e.depends_on_something())')
    sub(g,'region == r && self.is_movable(i)','region == r && (dartforge_js_ir::mutant(10) || self.is_movable(i))')
    sub(g,'let flat = !self.escapes[then.index()];','let flat = dartforge_js_ir::mutant(1) || !self.escapes[then.index()];')
    sub(g,'''            let free = left
                .iter()
                .position(|&(p, _)| !(left.iter()).any(|&(q, v)| q != p && self.reads(v, p)));''','''            let free = if dartforge_js_ir::mutant(4) { Some(0) } else { left
                .iter()
                .position(|&(p, _)| !(left.iter()).any(|&(q, v)| q != p && self.reads(v, p))) };''')
    sub(o,'|| can_throw(g, node.op, &node.inputs, &value)','|| !crate::mutant(9) && can_throw(g, node.op, &node.inputs, &value)')
    sub(b,'            if var.flags.has(VarFlags::IN_TRY) {','            if !crate::mutant(6) && var.flags.has(VarFlags::IN_TRY) {')
    for t,n in (('            // A `finally` runs on the way.\n            ',5),('        // What the iterations before this one wrote.\n        ',2),('        // The body may have stopped anywhere.\n        ',11)):
        sub(b,t+'self.a.clobber(EVERYTHING);',f'if !crate::mutant({n}) {{ self.a.clobber(EVERYTHING); }}')
    sub(a,'} else if !v(0).nullable() || !v(1).nullable() {','} else if crate::mutant(8) || !v(0).nullable() || !v(1).nullable() {')
    sub(a,'    world.effects(call.callee)','    if crate::mutant(7) { return SideEffects::reads(INSTANCE); }\n    world.effects(call.callee)')
    sub(f,'c == to || !classes.disjoint(classes.instances(c), classes.instances(to))','c == to || if dartforge_js_ir::mutant(12) { classes.is_subtype(c, to) } else { !classes.disjoint(classes.instances(c), classes.instances(to)) }')
    sub(f,'            None => Value::NULL,','            None => if dartforge_js_ir::mutant(13) { Value::EMPTY } else { Value::NULL },')
    sub('js_ir/src/value.rs','        let class = p.class(c);\n        class.supertype_class.or(match','        let class = p.class(c);\n        if crate::mutant(14) { return class.supertype_class; }\n        class.supertype_class.or(match')
    sub(g,'if self.is_silent(n) || self.expressions.contains(&n) {','if self.is_silent(n) || !dartforge_js_ir::mutant(16) && self.expressions.contains(&n) {')
    sub(a,'        let r = if known {','        let r = if known || crate::mutant(17) {')
    sub(a,'''            // writes nothing that what is after it (a `finally`) would ask for.
''','''            // writes nothing that what is after it (a `finally`) would ask for.
            if crate::mutant(18) && let Some(place) = place {
                self.graph.nodes[n.index()].region = ENTRY;
                let v = if is_set { *key.2.last().expect("a value") } else { n };
                self.store(place, v);
            }
''')
    sub(g,'if !starts_as_string {','if if dartforge_js_ir::mutant(19) { !parts[0].starts_with(\'"\') } else { !starts_as_string } {')
    sub(e,'if starts_as_string == Some(false) {','if if dartforge_js_ir::mutant(19) { !parts[0].starts_with(\'"\') } else { starts_as_string == Some(false) } {')
    sub(g,'op if op.is_check() && self.receivers','op if !dartforge_js_ir::mutant(15) && op.is_check() && self.receivers')


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--out", required=True)
    p.add_argument("--count", type=int, default=30)
    p.add_argument("--seed", type=int, default=20000)
    p.add_argument("--jobs", type=int, default=4)
    p.add_argument("--no-verify", action="store_true")
    p.add_argument("--only", default=",".join(map(str, DEFECTS)))
    a = p.parse_args()
    out = os.path.abspath(a.out)
    tree = os.path.join(out, "tree")
    os.makedirs(tree, exist_ok=True)
    shutil.rmtree(os.path.join(tree, "crates"), ignore_errors=True)
    for name in os.listdir(ROOT):
        if name in ("target", ".git", "references", "corpus"):
            continue
        source, copy = os.path.join(ROOT, name), os.path.join(tree, name)
        if os.path.isdir(source):
            shutil.copytree(source, copy, symlinks=True, dirs_exist_ok=True)
        else:
            shutil.copy(source, copy)
    mutate(os.path.join(tree, "crates"))
    target = os.path.join(out, "target")
    subprocess.run(
        ["cargo", "build", "--release", "--locked", "-j", str(a.jobs), "-p", "dartforge-emit-js-production"],
        cwd=tree, env={**os.environ, "CARGO_TARGET_DIR": target}, check=True)
    missed = []
    for n in map(int, a.only.split(",")):
        run = subprocess.run(
            [sys.executable, os.path.join(ROOT, "scripts/fuzz-js-ssa.py"), "--bin", os.path.join(target, "release"),
             "--out", os.path.join(out, "programs"), "--seed", str(a.seed), "--count", str(a.count), "--jobs", str(a.jobs)] + ["--no-verify"] * a.no_verify,
            env={**os.environ, "MUTANT": str(n)}, capture_output=True, encoding="utf-8", errors="replace")
        seen = [l for l in run.stdout.splitlines() if l.startswith("seed") and not re.search("vm-|invalid", l)]
        ran = f"{a.count} programs" in run.stdout
        print(f"defect {n:2}: {len(seen):3} of {a.count} programs  {DEFECTS[n]}", flush=True)
        if not ran or bool(seen) != (n != 0):
            missed.append(n)
    if missed:
        print("WRONG:", missed)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
