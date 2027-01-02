#!/bin/bash
# run.sh: the two cases on the VM, dart2js (-O1, -O2) and dartdevc-like main at each level, both SDKs
. target/tmp-macrust/ms/env.sh; cd target/tmp-macrust/h7/as/case
mkdir -p o; T=$DISK/tools/dart; r='globalThis.self=globalThis;require(process.argv[1])'
for f in 1111*.dart 1112*.dart; do n=${f:0:4}
  for v in 3.6.2 3.14.5; do $T/$v/dart-sdk/bin/dart $f > o/$n.vm.$v.txt 2>&1
    for l in 1 2; do $T/$v/dart-sdk/bin/dart compile js -O$l --no-source-maps $f -o o/$n.d.$v.$l.js > o/$n.d.$v.$l.log 2>&1; node -e "$r" $PWD/o/$n.d.$v.$l.js > o/$n.d.$v.$l.txt 2>&1; done; done
  for l in 1 2 3 4; do DARTFORGE_SDK_LIB=$T/3.6.2/dart-sdk/lib ../../bin-f0/dartforge-jsprod $f -O$l -o o/$n.m.$l.js --dart-sdk-js runtime/ddc/dart_sdk.js > o/$n.m.$l.log 2>&1; node -e "$r" $PWD/o/$n.m.$l.js > o/$n.m.$l.txt 2>&1; done
  for x in o/$n.*.txt; do echo "$x lines $(wc -l < $x) differ-from-dart2js-3.6.2-O1 $(diff o/$n.d.3.6.2.1.txt $x | grep -c '^[<>]')"; done; done; echo CASE-DONE
