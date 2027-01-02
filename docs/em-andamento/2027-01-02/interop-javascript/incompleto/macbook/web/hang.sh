#!/bin/bash
# hang.sh SET [BROWSER...]: each program of www/_corpus/SET alone in a browser of the MacBook, with 60 s to answer.
W=$(cd "$(dirname "$0")/.." && pwd); S=$1; shift; export IDLE=${IDLE:-60}
for b in ${@:-firefox webkit}; do for n in $(python3 -c "import json;print(*json.load(open('$W/www/_corpus/$S/list.json')))"); do
  bash "$W/web/remote.sh" $b "$W/www" "$W/results/hang" "__corpus.html?set=$S&only=$n&quiet=1500"
  python3 - "$W/results/hang/results.jsonl" $b $n <<'P'
import json, sys
r = list(map(json.loads, open(sys.argv[1]))); p = [x["out"] for x in r if x["kind"] == "program"]
print(sys.argv[2], sys.argv[3], f"ends, {len(p[0])} lines, last {p[0][-1:]!r}"[:200] if p else "STOPS: " + str([x["kind"] for x in r]), flush=True)
P
done; done
