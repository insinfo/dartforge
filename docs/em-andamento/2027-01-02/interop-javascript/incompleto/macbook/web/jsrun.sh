#!/bin/bash
# jsrun.sh BIN SDK_LIB DDC_JS CORPUS OUT MODE: compiles every program of CORPUS to JavaScript, in production (MODE prod, -O4; MODE
# legacy, the same for old browsers) or development (MODE dev). Runs unchanged on both machines (bash 3.2). Failures go to OUT/failed.txt.
BIN=$1; export DARTFORGE_SDK_LIB=$2 DARTFORGE_DART_SDK_JS=$3; OUT=$5; MODE=$6
rm -rf "$OUT"; mkdir -p "$OUT"; : > "$OUT/failed.txt"
cd "$4" || exit 1; n=0; s=$(date +%s)
P=-O4; [ $MODE = legacy ] && P='-O4 --legacy-browsers'
for f in *; do
  m=$f; [ -d "$f" ] && m=$f/main.dart; [ -f "$m" ] || continue; case $m in *.dart) ;; *) continue ;; esac
  p=""; [ -f "$f/.dart_tool/package_config.json" ] && p="--packages $f/.dart_tool/package_config.json"
  k=${f%.dart}; n=$((n + 1)); mkdir -p "$OUT/$k"
  if [ $MODE != dev ]; then "$BIN/dartforge-jsprod" $P $p "$m" -o "$OUT/$k/main.js" > "$OUT/log" 2>&1 || echo "$MODE $k exit $? $(grep -v '^note' "$OUT/log" | head -1 | cut -c1-120)" >> "$OUT/failed.txt"
  else
    "$BIN/dartforge" compile-js $p -o "$OUT/$k" "$m" > "$OUT/log" 2>&1 || echo "dev $k exit $? $(head -1 "$OUT/log" | cut -c1-120)" >> "$OUT/failed.txt"
    rm -f "$OUT/$k/dart_sdk.js"
  fi
done
rm -f "$OUT/log"; echo "$n programs, $(wc -l < "$OUT/failed.txt" | tr -d ' ') failed, $(( $(date +%s) - s )) s"
