#!/bin/bash
# d2j.sh CORPUS BROWSERS PROGRAM...: the programs as the dart2js of 3.6.2 compiles them (-O4), in the same browsers of the MacBook,
# next to what ours printed there (results/corpus-BROWSER): tells a difference of the engine from one of ours.
W=$(cd "$(dirname "$0")/.." && pwd); DART=$DISK/tools/dart/3.6.2/dart-sdk/bin/dart; R=$W/results
C=$1; B=$2; shift 2; O=$R/corpus-js-d2j; WWW=$W/www-d2j; rm -rf "${O:?}"; mkdir -p "$O" "$WWW"
for k in "$@"; do mkdir -p "$O/$k"; "$DART" compile js -O4 --no-source-maps -o "$O/$k/main.js" "$C/$k.dart" > "$O/$k/log" 2>&1 || echo "$k: not compiled"; done
bash "$W/web/corpusprep.sh" "$WWW/_corpus" d2j="$O"
for b in $B; do bash "$W/web/remote.sh" $b "$WWW" "$R/d2j-$b" "__corpus.html?set=d2j&quiet=${QUIET:-1500}"
  echo "== $b: ours against dart2js"; python3 "$W/web/corpuscmp.py" "$R/corpus-$b" "$R/d2j-$b" d2j; done
