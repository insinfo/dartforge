#!/usr/bin/env python3
"""Do the verifier of the HIR and the random programs see a defect of its passes?

Copies the sources to DIR/tree, puts in the defects below, each behind
`MUTANT=n`, builds, and runs COUNT random programs (`fuzz-js-ssa.py --native`)
with each one. Every defect must fail at least one program, and none (0) must
not. The SDK is compiled without defects: only the code of the program has them.
A defect whose text is no longer in the source stops here: write it again for the
new text, or it no longer measures anything.

  mutate-hir.py --out DIR [--count N] [--seed N] [--jobs N] [--only 0,3] [--no-verify]

With --no-verify only what the programs print tells a defect.
"""

import argparse
import os
import re
import shutil
import subprocess
import sys

P = "crates/emit_native/src/optimize/"
# The defect, the file, the text and what takes its place.
DEFECTS = {
    1: ("a `phi` receives the neutral value of a local", "mem2reg.rs",
        "entries[s].push((phi, ids[b], current));",
        "entries[s].push((phi, ids[b], if MUTANT { default_constant(locals[&l]) } else { current }));"),
    2: ("a `phi` does not ask for others", "mem2reg.rs",
        "                    queue.push(y);\n", "                    if !MUTANT { queue.push(y); }\n"),
    3: ("a removed edge stays in the `phi`s", "simplify.rs",
        "            incoming.retain(|(o, _)| *o != origin);", "            incoming.retain(|(o, _)| MUTANT || *o != origin);"),
    4: ("the entries of a removed block stay in the `phi`s", "simplify.rs",
        "incoming.retain(|(o, _)| !dead_set.contains(o));", "incoming.retain(|(o, _)| MUTANT || !dead_set.contains(o));"),
    5: ("a check removed after a call that may throw", "simplify.rs",
        "                && do_not_throw.contains(symbol)\n", "                && (MUTANT || do_not_throw.contains(symbol))\n"),
    6: ("the externs do not throw", "effects.rs",
        "            effects_of(name).throws\n", "            !MUTANT && effects_of(name).throws\n"),
    7: ("the callers of a function that throws do not", "effects.rs",
        "        if let Some(cs) = callers.get(s) {", "        if !MUTANT && let Some(cs) = callers.get(s) {"),
    8: ("a value replaced by one that is gone", "simplify.rs",
        "                && steps < values.len()\n", "                && !MUTANT && steps < values.len()\n"),
    9: ("a comparison of constants with the other limit", "simplify.rs",
        "ICmpOp::Slt => x < y,", "ICmpOp::Slt => if MUTANT { x <= y } else { x < y },"),
    10: ("the successors of a split block keep the old edge", "inline.rs",
         "                            *o = continuation;", "                            if !MUTANT { *o = continuation; }"),
    11: ("a copied `finally` does not discard the exception", "inline.rs",
         "            if !throws\n", "            if (MUTANT || !throws)\n"),
    12: ("the arguments of a copy in the other order", "inline.rs",
         "    for ((p, _, _), a) in target.params.iter().zip(&args) {",
         "    let order: Vec<&Operand> = if MUTANT { args.iter().rev().collect() } else { args.iter().collect() };\n"
         "    for ((p, _, _), a) in target.params.iter().zip(order) {"),
    13: ("an object written into another does not escape", "escape.rs",
         "                        && candidates.contains_key(x)\n                    {\n                        escaped.insert(*x);\n                    }\n                    candidates",
         "                        && candidates.contains_key(x)\n                    {\n                        if !MUTANT { escaped.insert(*x); }\n                    }\n                    candidates"),
    14: ("an object of a loop keeps the fields of the turn before", "escape.rs",
         "                    initializations.remove(&inst.0).unwrap_or_default()\n",
         "                    initializations.remove(&inst.0).filter(|_| !MUTANT).unwrap_or_default()\n"),
}
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def mutate(tree):
    root = os.path.join(tree, "crates/emit_native/src/lib.rs")
    with open(root, "a", encoding="utf-8", newline="\n") as f:
        f.write('''
pub(crate) fn mutant(n: u32) -> bool {
    static M: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *M.get_or_init(|| std::env::var("MUTANT").ok().and_then(|v| v.parse().ok()).unwrap_or(0)) == n
}
''')
    for n, (_, name, old, new) in DEFECTS.items():
        path = os.path.join(tree, P, name)
        with open(path, encoding="utf-8") as f:
            s = f.read()
        if s.count(old) != 1:
            sys.exit(f"defect {n}, {name}: {s.count(old)} times: {old}")
        with open(path, "w", encoding="utf-8", newline="\n") as f:
            f.write(s.replace(old, new.replace("MUTANT", f"crate::mutant({n})")))


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--out", required=True)
    p.add_argument("--count", type=int, default=10)
    p.add_argument("--seed", type=int, default=20000)
    p.add_argument("--jobs", type=int, default=4)
    p.add_argument("--no-verify", action="store_true")
    p.add_argument("--only", default=",".join(map(str, [0, *DEFECTS])))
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
    mutate(tree)
    target = os.path.join(out, "target")
    subprocess.run(
        ["cargo", "build", "--release", "--locked", "-j", str(a.jobs), "-p", "dartforge-cli", "--features", "dartforge-cli/native"],
        cwd=tree, env={**os.environ, "CARGO_TARGET_DIR": target}, check=True)
    env = {**os.environ, "DARTFORGE_NATIVE_CACHE": os.path.join(out, "cache")}

    def programs(mutant, count):
        run = subprocess.run(
            [sys.executable, os.path.join(ROOT, "scripts/fuzz-js-ssa.py"), "--native", "--bin", os.path.join(target, "release"),
             "--out", os.path.join(out, "programs"), "--seed", str(a.seed), "--count", str(count), "--jobs", str(a.jobs)] + ["--no-verify"] * a.no_verify,
            env={**env, "MUTANT": str(mutant)}, capture_output=True, encoding="utf-8", errors="replace")
        if f"{count} programs" not in run.stdout:
            sys.exit(f"defect {mutant}: the programs did not run\n{run.stdout[-2000:]}{run.stderr[-2000:]}")
        return [l for l in run.stdout.splitlines() if l.startswith("seed") and not l.endswith("invalid")]

    # Compiles the SDK, without defects.
    programs(0, 1)
    missed = []
    for n in map(int, a.only.split(",")):
        seen = programs(n, a.count)
        how = ", ".join(sorted({re.sub(r"^seed \d+: ", "", l) for l in seen}))
        print(f"defect {n:2}: {len(seen):3} of {a.count} programs  {DEFECTS[n][0] if n else 'none'}  {how}", flush=True)
        if bool(seen) != (n != 0):
            missed.append(n)
    if missed:
        print("WRONG:", missed)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
