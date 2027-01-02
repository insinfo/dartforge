# js403dev.sh FILE [BINDIR]: dartdevc of both versions and our development output on one interop program
cd $DARTFORGE; D=$PWD; f=$(cd $(dirname $1) && pwd)/$(basename $1); n=$(basename $f .dart); B=${2:-target/tmp-main/bin/bc56af415}; T=$TOOLS/dart
export PATH=$TOOLS/rea/node-v24.21.0-darwin-arm64/bin:$PATH; P=$(dirname $f)/.dart_tool/package_config.json
for v in 3.6.2 3.14.5; do S=$T/$v/dart-sdk; J=$D/runtime/ddc/dart_sdk.js; [ $v = 3.14.5 ] && J=$D/target/tmp-js-infer/fichas/ddcw/s314/dart_sdk.js; O=$D/target/tmp-js-infer/fichas/js403/out/$n/ddc.$v; mkdir -p $O
(cd $(dirname $f) && $S/bin/dart $S/bin/snapshots/dartdevc.dart.snapshot --packages=$P --modules=es6 -o $O/$n.js $n.dart) 2>&1 | head -5; sed -i '' "s#from 'dart_sdk.js'#from 'file://$J'#" $O/$n.js
X=$(grep -m1 '^export {' $O/$n.js | sed 's/export { *//; s/[, }].*//'); G=$(sed -n 's/^export { *[^ ,]* as \([^ ,]*\).*/\1/p' $O/$n.js|head -1);echo "import { ${G:-$X} as m } from './$n.js'; m.main();" > $O/main.mjs; echo '{"type":"module"}' > $O/package.json; node $O/main.mjs > $O.txt 2>&1; done
cd target/tmp-js-infer/fichas/js403/out/$n; cmp ddc.3.6.2.txt ddc.3.14.5.txt && echo "DDC equal"; cat ddc.3.6.2.txt
O=$PWD/dev; mkdir -p $O; $D/$B/dartforge compile-js $f -o $O --packages $P 2>&1 | grep -v arning | head; ls $O | head
