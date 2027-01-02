#!/bin/bash
# rest.sh PID: after all.sh (PID) ends: development builds, Safari with www/, the parse page in Firefox, corpus/js.
W=$(cd "$(dirname "$0")/.." && pwd); R=$W/results; export IDLE=1500
while kill -0 "$1" 2>/dev/null; do sleep 20; done
echo "=== development, Firefox"; TAG=-dev WWW=$W/www-dev TIMEOUT=60000 VARIANTS=dart2js-prod,dartforge-dev,dartforge-dev-js59 "$W/macbook.sh" web firefox
echo "=== development, Safari"; TAG=-dev WWW=$W/www-dev TIMEOUT=60000 VARIANTS=dart2js-prod,dart2js-dev-nopo,dartforge-dev-nopo,dartforge-dev-nopo-js59,dartforge-dev-nopowr "$W/macbook.sh" web webkit
echo "=== HEAD, Safari"; TAG=-head WWW=$W/www TIMEOUT=60000 VARIANTS=dart2js-prod,dartforge-legacy "$W/macbook.sh" web webkit
bash "$W/web/remote.sh" firefox "$W/www-matrix" "$R/parse-firefox" '__corpus.html?set=parse'
grep '"program"' "$R/parse-firefox/results.jsonl" > "$R/parse-firefox.txt"; cut -c1-150 "$R/parse-firefox.txt"
"$W/macbook.sh" corpus; echo REST-DONE
