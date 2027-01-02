#!/bin/bash
# off.sh: the SDK's own tests of dart:html (3.6.2) by the published main, and the same outputs with the new runtime
. target/tmp-macrust/ms/env.sh
J=target/tmp-macrust/h7/adv; B=target/tmp-main/bin/$B7/dartforge-jsprod
cd target/tmp-macrust/suite/w || exit 1
export DARTFORGE_CACHE_DIR=$J/../j234/n/cache7
one() {
  f=$1; n=$(echo "${f#tests/lib/}" | tr / . | sed 's/\.dart$//')
  "$B" "$f" --packages .dart_tool/package_config.json -O1 -o "$J/off7-m/$n.js" --sdk $DISK/tools/dart/3.6.2/dart-sdk/lib > "$J/off7-m/$n.log" 2>&1 || { rm -f "$J/off7-m/$n.js"; echo "FAIL $n"; return; }
  "$B" "$f" --packages .dart_tool/package_config.json -O1 -o "$J/off7-n/$n.js" --sdk $J/../j234/sim7/lib > "$J/off7-n/$n.log" 2>&1 || { rm -f "$J/off7-n/$n.js"; echo "LAZY $n"; }
}
export -f one; export B J
find tests/lib/html tests/lib/js -name '*_test.dart' | sort | xargs -P 4 -I{} bash -c 'one {}'
for d in off7-m off7-n; do cp $J/mn-1/index.html $J/mn-1/frame.html $J/$d/; (cd $J/$d; ls *.js | sed 's/\.js$//') > $J/$d.all; done
comm -12 $J/off7-m.all $J/off7-n.all > $J/off7-m/list.txt; cp $J/off7-m/list.txt $J/off7-n/list.txt; wc -l $J/off7-m/list.txt
