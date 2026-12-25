#!/usr/bin/env bash
# probe.sh: small programs on the official tools and ours, and then the reduction of the programs of a DartFuzz round that differ.
set -uo pipefail
cd "$(dirname "$0")"; P=$PWD; R=$PWD/../../..; O=$R/short-reports; rm -rf "$O"; mkdir -p "$O"
curl -sSfL -o /tmp/d14.zip https://storage.googleapis.com/dart-archive/channels/stable/release/3.14.5/sdk/dartsdk-linux-x64-release.zip && unzip -q /tmp/d14.zip -d /tmp/d14
export NODE=node FORGE=$R/target/release/dartforge JSPROD=$R/target/release/dartforge-jsprod PYTHONDONTWRITEBYTECODE=1
D14=/tmp/d14/dart-sdk
for p in environment zeros views; do
  mkdir -p /tmp/$p "$O/$p"; cd /tmp/$p; cp $P/$p.dart .
  timeout 60 $DART_SDK/bin/dart $p.dart > "$O/$p/vm36.txt" 2>&1; timeout 60 $D14/bin/dart $p.dart > "$O/$p/vm314.txt" 2>&1
  for l in O1 O2 O3 O4; do for v in 36 314; do
    s=$DART_SDK; [ $v = 314 ] && s=$D14
    timeout 180 $s/bin/dart compile js -$l --no-source-maps --no-minify -o d$v$l.js $p.dart > d$v$l.log 2>&1; timeout 60 node d$v$l.js > "$O/$p/dart2js$v-$l.txt" 2>&1
  done; done
  for l in O1 O2 O4; do for ssa in 0 1; do DARTFORGE_JSPROD_SSA=$ssa timeout 180 $JSPROD $p.dart -o o$l$ssa.js -$l --own-sdk --sdk $DART_SDK/lib > o.log 2>&1 || cat o.log; timeout 60 node o$l$ssa.js > "$O/$p/ours-$l-$ssa.txt" 2>&1; done; done
  timeout 180 $FORGE compile-js $p.dart -o dev --sdk $DART_SDK/lib > dev.log 2>&1 || cat dev.log; (cd dev && timeout 60 node main.mjs) > "$O/$p/ours-dev.txt" 2>&1
  tar -czf "$O/$p/js.tgz" d36O2.js d314O2.js oO21.js
  cd "$O/$p"; md5sum *.txt | sort | sed "s/^/$p /"
done
cd "$P"; python3 -I stub.py 2>&1 | tee "$O/stub.txt"
for s in $(sed -n 's/^reduce //p' "$O/stub.txt"); do
  t=${s#*:}; s=${s%:*}; echo "=== $s $t"; timeout 420 python3 ../reduce.py seeds/$s.dart $t "$O/$s.min.dart" --jobs 4 --seconds 330 2>&1 | tail -4
done
echo PROBE-DONE
