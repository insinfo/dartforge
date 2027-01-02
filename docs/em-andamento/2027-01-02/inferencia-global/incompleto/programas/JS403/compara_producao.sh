# js403.sh FILE [BINDIR]: dart2js of both versions and ours on one interop program, each level; outputs in fichas/js403/out
V=$TOOLS/dart; cd $DARTFORGE; f=$1; B=${2:-target/tmp-main/bin/bc56af415}
N=$TOOLS/rea/node-v24.21.0-darwin-arm64/bin/node; O=target/tmp-js-infer/fichas/js403/out/$(basename $f .dart); mkdir -p $O
for v in 3.6.2 3.14.5; do for o in -O1 -O4; do $V/$v/dart-sdk/bin/dart compile js $o -o $O/d.js $f | grep -i error; $N -e 'globalThis.self=globalThis;require(process.argv[1])' $PWD/$O/d.js > $O/$v$o.txt 2>&1; done; done
for o in -O1 -O4; do $B/dartforge-jsprod $f -o $O/o.js $o | grep rror; $N $O/o.js > $O/ours$o.txt 2>&1; done
cd $O; cmp 3.6.2-O1.txt 3.14.5-O1.txt && cmp 3.6.2-O4.txt 3.14.5-O4.txt && echo "versions equal"; diff 3.6.2-O1.txt 3.6.2-O4.txt && echo "levels equal"; echo "--- ours -O1"; diff 3.6.2-O1.txt ours-O1.txt; echo "--- ours -O4"; diff 3.6.2-O4.txt ours-O4.txt
