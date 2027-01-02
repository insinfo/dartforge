#!/bin/bash
# ddcrun.sh FILE: official dartdevc 3.6.2 and 3.14.5 + node
cd $(dirname $0); . ./env.sh; f=$(cd $(dirname $1); pwd)/$(basename $1); n=$(basename $1 .dart)
for v in 362 314; do d=tmp/ddc$v; mkdir -p $d; d=$PWD/$d; rm -f $d/$n.js
 if [ $v = 362 ]; then S=$D362; C="$S/bin/dart $S/bin/snapshots/dartdevc.dart.snapshot"; J=/Volumes/ssd_dock/MyRustProjects/dartforge/runtime/ddc/dart_sdk.js; else S=$D314; C="$S/bin/dartaotruntime $S/bin/snapshots/dartdevc_aot.dart.snapshot"; J=$PWD/ddc314/dart_sdk.js; fi
 echo "## $v"; (cd $(dirname $f); $C --modules=es6 -o $d/$n.js $n.dart 2>&1 | grep -v '^$' | head -${LINES_MAX:-6})
 [ -f $d/$n.js ] || continue
 sed -i '' "s#from 'dart_sdk.js'#from 'file://$J'#" $d/$n.js; e=$(sed -n 's/^export { *\([^ ,}]*\).*/\1/p' $d/$n.js | head -1)
 grep -o "^export {.*" $d/$n.js | grep -q " as " && e=$(sed -n 's/^export { *[^ ]* as \([^ ,}]*\).*/\1/p' $d/$n.js | head -1)
 echo '{"type":"module"}' > $d/package.json
 printf "import { $e as m } from './$n.js';\nm.main(...(m.main.length ? [[]] : []));\n" > $d/main_$n.mjs; node $d/main_$n.mjs 2>&1 | grep -v "^    at" | head -${LINES_MAX:-12}
done
