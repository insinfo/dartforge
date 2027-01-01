"""json-pair.py <before> <after>: the diagnostics of two `analyze --format=json` outputs that are not in both, by file."""
import collections, json, sys
def load(p):
    c = collections.Counter()
    for l in open(p, encoding="utf-8"):
        if not l.startswith("{"): continue
        for d in json.loads(l).get("diagnostics", []):
            x = d["location"]; c[(x["file"].split("/corpus/")[-1], x["range"]["start"]["line"], x["range"]["start"]["column"], d["code"], d["severity"])] += 1
    return c
a, b = load(sys.argv[1]), load(sys.argv[2])
print(sum(a.values()), "before,", sum(b.values()), "after")
for s, d in (("LOST", a - b), ("NEW", b - a)):
    for k in sorted(d): print(" ", s, *k)
