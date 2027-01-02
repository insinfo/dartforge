#!/usr/bin/env python3
"""corpuscmp.py RESULTS REFERENCE BROWSER: compares what the corpus programs printed. The lines that differ only because of the
engine are in engine-differences.tsv, next to this file (browsers, program, pattern in the line wanted, pattern in the line found,
reason: the rest of the two lines must be the same); the others, and the entries that match nothing any more, are shown."""
import json, os, re, sys
def load(d):
    return {r["name"]: r["out"] for r in map(json.loads, open(os.path.join(d, "results.jsonl"), encoding="utf-8")) if r["kind"] == "program"}
got, want, browser = load(sys.argv[1]), load(sys.argv[2]), sys.argv[3]
known = [l.rstrip("\n").split("\t") for l in open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "engine-differences.tsv"), encoding="utf-8") if l.strip() and l[0] != "#"]
known = [k for k in known if browser in k[0].split(",")]
used, same, engine, bad = set(), 0, 0, []
def accepted(n, a, b):
    """Are the lines equal once the parts that the entries of the program describe are left out of each?"""
    seen = set()
    for i, k in enumerate(known):
        if k[1] == n:
            (a, x), (b, y) = re.subn(k[2], "~", a), re.subn(k[3], "~", b)
            if x and y: seen.add(i)
    if a == b: used.update(seen)
    return a == b
for n, a in want.items():
    b = got.get(n)
    if b is None: bad.append((n, "did not run")); continue
    if a == b: same += 1; continue
    lines = [(i, *(x[i] if i < len(x) else "<end>" for x in (a, b))) for i in range(max(len(a), len(b)))]
    new = [(i, x, y) for i, x, y in lines if x != y and not accepted(n, x, y)]
    if not new: engine += 1; continue
    i, x, y = new[0]; bad.append((n, f"line {i + 1}: want {x[:140]!r} got {y[:140]!r}" + (f" and {len(new) - 1} more" if len(new) > 1 else "")))
print(f"{same}/{len(want)} programs print the same, {engine} differ only by the engine, {len(bad)} are new")
for n, text in bad: print(" ", n, text)
for i, k in enumerate(known):
    if i not in used: print("  no longer seen:", k[1], k[3])
