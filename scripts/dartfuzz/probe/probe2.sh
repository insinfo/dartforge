#!/usr/bin/env bash
# probe2.sh: the environment constructors and the folded constants, with -O0 and dartdevc too.
set -uo pipefail
cd "$(dirname "$0")"; P=$PWD; R=$PWD/../../..; O=$R/short-reports; rm -rf "$O"; mkdir -p "$O"
curl -sSfL -o /tmp/d14.zip https://storage.googleapis.com/dart-archive/channels/stable/release/3.14.5/sdk/dartsdk-linux-x64-release.zip && unzip -q /tmp/d14.zip -d /tmp/d14
FORGE=$R/target/release/dartforge; JSPROD=$R/target/release/dartforge-jsprod; J=$(cd "$R" && pwd)/runtime/ddc/dart_sdk.js; D14=/tmp/d14/dart-sdk; ls -la "$J"
for p in environment folding; do
  mkdir -p /tmp/$p "$O/$p"; cd /tmp/$p; cp $P/$p.dart .
  timeout 60 $DART_SDK/bin/dart $p.dart > "$O/$p/vm36.txt" 2>&1; timeout 60 $D14/bin/dart $p.dart > "$O/$p/vm314.txt" 2>&1
  for l in O0 O1 O2; do for v in 36 314; do
    s=$DART_SDK; [ $v = 314 ] && s=$D14
    timeout 180 $s/bin/dart compile js -$l --no-source-maps --no-minify -o d$v$l.js $p.dart > d$v$l.log 2>&1 || tail -3 d$v$l.log; timeout 60 node d$v$l.js > "$O/$p/dart2js$v-$l.txt" 2>&1; cp d$v$l.js "$O/$p/"
  done; done
  timeout 120 $DART_SDK/bin/dart $DART_SDK/bin/snapshots/dartdevc.dart.snapshot --modules=es6 -o ddc.mjs $p.dart
  sed -i "s|from 'dart_sdk.js'|from 'file://$J'|" ddc.mjs; e=$(grep -m1 '^export {' ddc.mjs | sed 's/^export { *//; s/ *}.*//; s/,.*//; s/.* as //')
  echo "import { dart, _isolate_helper } from 'file://$J'; import { $e as p } from './ddc.mjs'; p.main([]);" > run.mjs; timeout 60 node run.mjs > "$O/$p/ddc36.txt" 2>&1
  for ssa in 0 1; do DARTFORGE_JSPROD_SSA=$ssa timeout 180 $JSPROD $p.dart -o o$ssa.js -O2 --own-sdk --sdk $DART_SDK/lib; timeout 60 node o$ssa.js > "$O/$p/ours-O2-$ssa.txt" 2>&1; done
  timeout 180 $FORGE compile-js $p.dart -o dev --sdk $DART_SDK/lib; (cd dev && timeout 60 node main.mjs) > "$O/$p/ours-dev.txt" 2>&1
  cd "$O/$p"; md5sum *.txt | sort | sed "s/^/$p /"; echo "--- $p, dart2js 3.6.2 -O2"; cat dart2js36-O2.txt; for f in dart2js36-O0 dart2js314-O2 ddc36 ours-dev ours-O2-1 vm36; do echo "--- $f"; diff dart2js36-O2.txt $f.txt; done
done
echo PROBE-DONE
