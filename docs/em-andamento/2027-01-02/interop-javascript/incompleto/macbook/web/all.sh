#!/bin/bash
# all.sh: every browser run of the report, one after the other (hours on the MacBook while it is busy).
W=$(cd "$(dirname "$0")/.." && pwd); R=$W/results
for b in ${PARSE:-firefox webkit chrome}; do bash "$W/web/remote.sh" $b "$W/www-matrix" "$R/parse-$b" '__corpus.html?set=parse'
  python3 - "$R/parse-$b/results.jsonl" <<'P' > "$R/parse-$b.txt"
import json, sys
for l in open(sys.argv[1]):
    r = json.loads(l); print(r.get("name", r["kind"]), *r.get("out", [r.get("userAgent", "")]))
P
done
TIMEOUT=240000 "$W/macbook.sh" web firefox webkit chrome
s=f1s0,f1s1,f2s0,f2s1,f3s0,f3s1,f4s0,f4s1
TAG=-matrix WWW=$W/www-matrix TIMEOUT=240000 VARIANTS=dart2js-prod,$s "$W/macbook.sh" web chrome
TAG=-matrix WWW=$W/www-matrix TIMEOUT=240000 VARIANTS=dart2js-prod,$s,$(echo $s | sed 's/,/-gt,/g')-gt "$W/macbook.sh" web firefox webkit
echo ALL-DONE
