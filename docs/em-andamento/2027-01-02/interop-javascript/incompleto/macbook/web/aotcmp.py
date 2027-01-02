#!/usr/bin/env python3
"""aotcmp.py WANT GOT: compares what each program printed (and its exit code) with what want.sh wrote."""
import os, sys
w, g = sys.argv[1], sys.argv[2]
unstable = set(open(w + ".unstable").read().split())
read = lambda d, k: open(os.path.join(d, k), "rb").read()
ks = sorted(os.listdir(w)); ran = [k for k in ks if os.path.exists(os.path.join(g, k))]
failed = os.path.join(os.path.dirname(os.path.abspath(g)), "failed.txt")
failed = dict(l.rstrip("\n").split(": ", 1) for l in open(failed, encoding="utf-8") if ": " in l) if os.path.exists(failed) else {}
refused = [k for k in ks if read(w, k) == b"must be refused\n"]
right = [k for k in refused if k not in ran and "compilation error" in failed.get(k, "")]
ks = [k for k in ks if k not in refused]; ran = [k for k in ran if k not in refused]
exe = w + ".exe"
same = [k for k in ran if read(g, k) == read(w, k) or os.path.exists(os.path.join(exe, k)) and read(g, k) == read(exe, k)]
print(f"{len(same)} of {len(ran)} programs that compiled print what they must; {len(ks) - len(ran)} did not compile; {len(right)} of {len(refused)} that must be refused were")
for k in ks:
    if k not in ran: print("not compiled:", k, failed.get(k, "no record"))
for k in refused:
    if k not in right: print("not refused:", k, failed.get(k, "compiled"))
for k in ran:
    if k not in same:
        a, b = read(w, k).split(b"\n"), read(g, k).split(b"\n")
        i = next((i for i, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))
        print("differs:", k, "(unstable in the VM too)" if k in unstable else "", "line", i + 1, a[i:i+1], "|", b[i:i+1], "exits", a[-2:-1], b[-2:-1])
