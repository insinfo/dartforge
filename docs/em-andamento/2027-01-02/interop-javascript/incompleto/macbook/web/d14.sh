#!/bin/bash
# d14.sh: corpus/js compiled by dart2js 3.14.5 (-O4) in the browsers of the MacBook, against its own output in this machine's Chrome.
W=$(cd "$(dirname "$0")/.." && pwd); R=$W/results; export IDLE=${IDLE:-240}; Q="__corpus.html?set=d14"
bash "$W/web/local.sh" "$W/www" "$R/${D:-d14}-reference" "$Q" > /dev/null
for b in webkit firefox; do bash "$W/web/remote.sh" $b "$W/www" "$R/${D:-d14}-$b" "$Q&quiet=1500"; echo "== $b"; python3 "$W/web/corpuscmp.py" "$R/${D:-d14}-$b" "$R/${D:-d14}-reference" | tee "$R/${D:-d14}-$b.txt"; done
