#!/usr/bin/env bash
# probe5.sh: the text of native objects at every level of dart2js, minified or not, in both SDKs, with dartdevc and ours.
set -uo pipefail
cd "$(dirname "$0")"; P=$PWD; R=$(cd ../../.. && pwd); O=$R/short-reports; rm -rf "$O"; mkdir -p "$O"
curl -sSfL -o /tmp/d14.zip https://storage.googleapis.com/dart-archive/channels/stable/release/3.14.5/sdk/dartsdk-linux-x64-release.zip && unzip -q /tmp/d14.zip -d /tmp/d14
FORGE=$R/target/release/dartforge; JSPROD=$R/target/release/dartforge-jsprod; J=$R/runtime/ddc/dart_sdk.js; D14=/tmp/d14/dart-sdk
for p in interop html_few html_many plain texts; do
  mkdir -p /tmp/$p "$O/$p"; cd /tmp/$p; cp $P/$p.dart $P/prelude.cjs .
  for l in O1 O2 O3 O4; do for v in 36 314; do for m in minify no-minify; do
    s=$DART_SDK; [ $v = 314 ] && s=$D14; n=dart2js$v-$l-$m
    timeout 180 $s/bin/dart compile js -$l --no-source-maps --$m -o $n.js $p.dart > $n.log 2>&1 || tail -3 $n.log; timeout 60 node -r ./prelude.cjs $n.js > "$O/$p/$n.txt" 2>&1
  done; done; done
  timeout 120 $DART_SDK/bin/dart $DART_SDK/bin/snapshots/dartdevc.dart.snapshot --modules=es6 -o ddc.mjs $p.dart
  sed -i "s|from 'dart_sdk.js'|from 'file://$J'|" ddc.mjs; e=$(grep -m1 '^export {' ddc.mjs | sed 's/^export { *//; s/ *}.*//; s/,.*//; s/.* as //')
  echo "import { dart, _isolate_helper } from 'file://$J'; import { $e as p } from './ddc.mjs'; p.main([]);" > run.mjs; timeout 60 node -r ./prelude.cjs run.mjs > "$O/$p/ddc36.txt" 2>&1
  for l in O1 O2 O3 O4; do for ssa in 0 1; do DARTFORGE_JSPROD_SSA=$ssa timeout 180 $JSPROD $p.dart -o o$l$ssa.js -$l --own-sdk --sdk $DART_SDK/lib; timeout 60 node -r ./prelude.cjs o$l$ssa.js > "$O/$p/ours-$l-$ssa.txt" 2>&1; done; done
  wc -c o*.js | sed "s/^/$p bytes /"
  timeout 180 $FORGE compile-js $p.dart -o dev --sdk $DART_SDK/lib; (cd dev && timeout 60 node -r ../prelude.cjs main.mjs) > "$O/$p/ours-dev.txt" 2>&1
  cd "$O/$p"; md5sum *.txt | sort | sed "s/^/$p /"
done
echo PROBE-DONE
