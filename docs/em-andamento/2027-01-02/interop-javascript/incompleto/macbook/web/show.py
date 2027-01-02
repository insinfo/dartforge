#!/usr/bin/env python3
"""show.py RESULTS_DIR [REFERENCE_DIR]: one line per flow; with a reference, compares the DOM snapshots."""
import json, os, sys
def load(d):
    return [json.loads(l) for l in open(os.path.join(d, "results.jsonl"), encoding="utf-8") if l.strip()]
rows = load(sys.argv[1])
# Only the last attempt of a flow counts; the number of attempts is shown.
last = {(r['variant'], r['app'], r['flow']): r for r in rows if r['kind'] == 'flow'}
rows = [r for r in rows if r['kind'] != 'flow' or last[r['variant'], r['app'], r['flow']] is r]
ref = {}
if len(sys.argv) > 2:
    ref = {(r["app"], r["flow"], n): s for r in load(sys.argv[2]) if r["kind"] == "flow" and r["variant"] == "dart2js-prod" for n, s in r["snaps"].items()}
total = {}
for r in rows:
    if r["kind"] != "flow":
        print({k: v for k, v in r.items()}); continue
    t = total.setdefault(r["variant"], [0, 0, 0, 0, 0]); t[0] += 1; t[1] += r["ok"]; t[4] += r["ms"]
    diff = []
    for n, s in r["snaps"].items():
        want = ref.get((r["app"], r["flow"], n))
        if want is not None:
            t[2] += 1
            if want == s: t[3] += 1
            else:
                a, b = want.split("\n"), s.split("\n")
                diff.append(n + ": " + str(next(((x, y) for x, y in zip(a, b) if x != y), (len(a), len(b)))))
    print(f'{r["variant"]:15} {r["app"]:9} {r["flow"]:16} {"ok  " if r["ok"] else "FAIL"} {r["ms"]:6} ms' + (f' attempt {r["attempt"]}' if r.get("attempt", 1) > 1 else ""), "" if r["ok"] else r["error"][:200], " | ".join(e[:260] for e in r["errors"][:3]), *("DOM " + d[:300] for d in diff))
for v, (n, ok, s, same, ms) in total.items():
    print(f"TOTAL {v}: {ok}/{n} flows, {same}/{s} DOM snapshots equal to the reference, {ms} ms")
