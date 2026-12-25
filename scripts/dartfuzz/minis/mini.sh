#!/usr/bin/env bash
# mini.sh: the small programs of this folder on the official tools of two SDKs and on DartForge, for CircleCI.
set -uo pipefail
cd "$(dirname "$0")"; H=$PWD; R=$H/../../..; O=$R/short-reports; rm -rf "$O"; mkdir -p "$O" /tmp/m/lit
curl -sSfL -o /tmp/d14.zip https://storage.googleapis.com/dart-archive/channels/stable/release/3.14.5/sdk/dartsdk-linux-x64-release.zip && unzip -q /tmp/d14.zip -d /tmp/d14
export D36=$DART_SDK D14=/tmp/d14/dart-sdk F=$R/target/release/dartforge J=$R/target/release/dartforge-jsprod
cp strings.dart /tmp/m/; python3 literals.py /tmp/m/lit; cd /tmp/m
for v in 36 14; do D=D$v; D=${!D}
  timeout 60 $D/bin/dart strings.dart > "$O/strings.vm$v.txt" 2>&1; timeout 100 $D/bin/dart compile exe strings.dart -o s$v > /dev/null 2>&1; timeout 60 ./s$v > "$O/strings.exe$v.txt" 2>&1; done
timeout 900 $F aot strings.dart f0 > "$O/strings.aot.txt" 2>&1; timeout 60 ./f0 >> "$O/strings.aot.txt" 2>&1; timeout 300 $F run strings.dart > "$O/strings.jit.txt" 2>&1
one() { p=$1; n=$(basename $p .dart); d=/tmp/m/w/$n; mkdir -p $d; L=$d/line; : > $L
  put() { printf '%s=%s; ' "$1" "$(head -c 3000 $d/o | grep -vE '^(Generated|Compiled|Info|Analyzing)' | grep -m1 -oE 'error (•|-) .*|Error: .*|^-?[0-9.e+]+ (true|false) (true|false)|^\[.*|.+' | cut -c1-120)" >> $L; }
  for v in 36 14; do D=D$v; D=${!D}
    timeout 60 $D/bin/dart analyze $p 2>&1 | grep -E '^ *error ' > $d/o; [ -s $d/o ] || echo clean > $d/o; put an$v; timeout 60 $D/bin/dart $p > $d/o 2>&1; put vm$v
    timeout 90 $D/bin/dart compile js -O2 $p -o $d/x$v.js > $d/o 2>&1 && node $d/x$v.js > $d/o 2>&1; put js$v; timeout 90 $D/bin/dart compile exe $p -o $d/x$v > $d/o 2>&1 && $d/x$v > $d/o 2>&1; put exe$v; done
  timeout 200 $F aot $p $d/f > $d/o 2>&1 && $d/f > $d/o 2>&1; put OUR_aot; timeout 90 $F compile-js $p -o $d/dev > $d/o 2>&1 && node $d/dev/main.mjs > $d/o 2>&1; put OUR_dev; timeout 90 $J $p -o $d/p.js -O2 > $d/o 2>&1 && node $d/p.js > $d/o 2>&1; put OUR_js
  echo "$n: $(cat $L)"; }
export -f one; ls lit/lit_{ifnull_none,ifnull_nonnull,ifnull_dynamic,double}__*.dart | xargs -P 3 -I{} bash -c 'one {}' | sort > "$O/literals.txt"
cat "$O/literals.txt"; for t in exe36 vm14 exe14 aot jit; do echo "== strings: vm36 against $t"; diff "$O/strings.vm36.txt" "$O/strings.$t.txt" | grep '^[<>]'; done
# Last, because it can take all the memory of the machine: the first --optimize, with an empty cache, of one program at a time.
echo 'void main() { print("ready"); }' > hello.dart
for p in hello strings; do
  export DARTFORGE_CACHE_DIR=/tmp/m/cache-$p; echo "== first --optimize of $p.dart: seconds, MB of the compiler"
  $F aot $p.dart o-$p --optimize > opt-$p.txt 2>&1 & pid=$!; s=0; top=0
  while kill -0 $pid 2>/dev/null; do
    mb=$(ps -axo rss=,comm= | awk '/dartforge|clang|lld/{n+=$1} END{print int(n/1024)}'); [ $mb -gt $top ] && top=$mb; [ $((s % 10)) = 0 ] && echo "$s $mb"
    [ $mb -gt 6200 ] && { echo "$s $mb: ended here, before the machine has no memory"; kill -9 $pid; }; sleep 1; s=$((s + 1)); done
  echo "end: $s s, most $top MB"; tail -3 opt-$p.txt
done
timeout 60 ./o-strings > "$O/strings.opt.txt" 2>&1 && diff "$O/strings.vm36.txt" "$O/strings.opt.txt" | grep '^[<>]'; echo MINI-DONE
