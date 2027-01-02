# sim.sh SHA TREE IDS CASE...: cases with the JavaScript of the binary of main, over SDK texts with the edits of TREE; both profiles, both SDKs
cd "$(dirname "$0")"; . ../../env.sh; B=../../../tmp-main/bin/$1; T=$2; IDS=$3; shift 3; D=/Volumes/DISK/tools/dart; export DARTFORGE_CACHE_DIR=$PWD/cache; lim() { perl -e 'alarm 150; exec @ARGV' "$@"; }
for v in 3.6.2 3.14.5; do S=$PWD/sdk-$v; mkdir -p $S; cp -cRf $D/$v/dart-sdk/lib $S/; cp $D/$v/dart-sdk/version $S/; [ $v = 3.14.5 ] && /usr/bin/python3 -I edit.py $T $IDS prod $S/lib || /usr/bin/python3 -I edit.py $T $IDS prod $S/lib; done
for c in "$@"; do n=$(basename $c .dart); lim $D/3.6.2/dart-sdk/bin/dart $c > $n.vm 2>&1
for v in 3.6.2 3.14.5; do for l in 1 2 3 4; do for s in 0 1; do DARTFORGE_SDK_LIB=$PWD/sdk-$v/lib DARTFORGE_DART_SDK=$PWD/sdk-$v DARTFORGE_JSPROD_SSA=$s lim $B/dartforge-jsprod $c --sdk $PWD/sdk-$v/lib -O$l -o $n.js > log 2>&1 || { echo "$n $v -O$l ssa=$s refused"; grep -m3 rror log; continue; }
{ echo 'globalThis.self=globalThis;'; cat $n.js; } > r.js; lim $NODE r.js > $n.out 2>&1; echo "$n $v -O$l ssa=$s different $(diff $n.vm $n.out | grep -c '^<') of $(wc -l < $n.vm)"; done; done; done
lim $B/dartforge compile-js $c -o dev-$n --sdk $D/3.6.2/dart-sdk/lib > log 2>&1 || { echo "$n dev refused"; tail -3 log; continue; }
lim $NODE dev-$n/main.mjs > $n.dev0 2>&1; echo "$n dev before: different $(diff $n.vm $n.dev0 | grep -c '^<')"
/usr/bin/python3 -I edit.py $T $IDS dev dev-$n/dart_sdk.js; lim $NODE dev-$n/main.mjs > $n.dev1 2>&1; echo "$n dev after: different $(diff $n.vm $n.dev1 | grep -c '^<')"; diff $n.vm $n.dev1 | head -6; done
