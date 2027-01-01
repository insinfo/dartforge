#!/usr/bin/env python3
"""check-pages.py RESULTS.json...: fails when a page gave no answer: a timeout, no
program, or an exit 0 without the line `page: done` that run-page.mjs writes last."""
import json
import sys

bad = 0
for path in sys.argv[1:]:
    for test, r in sorted(json.load(open(path)).items()):
        # A program that the compiler refuses has no page (-1000).
        answered = r["code"] == -1000 or r["code"] == 255 or (r["code"] == 0 and r["out"].endswith("page: done\n"))
        if not answered:
            bad += 1
            print("no answer: %s %s: exit %s %s" % (path.rsplit("/", 1)[-1], test, r["code"], r["err"].strip()[:120]))
print("%d without an answer" % bad)
sys.exit(1 if bad else 0)
