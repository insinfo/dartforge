# JS190 and JS191: main (HEAD^), the two diffs, and the second alone off.
R=$PWD; mkdir -p /tmp/r /tmp/v /tmp/bin; L=$R/.ci-apps/lab; cd /tmp/v; cp $L/*.dart $L/*.cjs .
cp $R/target/release/dartforge-jsprod /tmp/bin/new
(cd $R && git checkout -q HEAD^ -- crates && cargo build --locked --release -p dartforge-emit-js-production 2>&1 | tail -3 && cp target/release/dartforge-jsprod /tmp/bin/main && git checkout -q HEAD -- crates)
cmp /tmp/bin/new /tmp/bin/main && echo "the same compiler"
run() { { echo 'globalThis.self ??= globalThis;'; cat $1; } > x.js; timeout 120 node -r ./setup.cjs x.js 2>&1; }
each() { { echo 'globalThis.self ??= globalThis;'; cat $1; } > x.js; for i in $(seq 0 99); do timeout 60 node -r ./setup.cjs x.js $i 2>&1 | tee y.txt; grep -q @@DONE y.txt && break; done; }
one() { out=$1; shift; "$@" > c.log 2>&1 || { echo "COMPILE $out"; tail -5 c.log; }; }
for l in 2 4; do p=bench
  dart compile js -O$l --no-source-maps -o /tmp/r/$p-dart2js-$l.js $p.dart > c.log 2>&1
  one $p-new-$l /tmp/bin/new $p.dart -o /tmp/r/$p-new-$l.js -O$l; one $p-main-$l /tmp/bin/main $p.dart -o /tmp/r/$p-main-$l.js -O$l
  DARTFORGE_JSPROD_HOST_OBJECTS=0 one $p-js190-$l /tmp/bin/new $p.dart -o /tmp/r/$p-js190-$l.js -O$l
done
for f in /tmp/r/bench-*.js; do run $f > $f.txt; echo "$(basename $f): $(stat -c %s $f) bytes, $(tail -1 $f.txt)"; done
for p in objects first; do r=run; [ $p = objects ] && r=each; for l in 1 2 3 4; do
  dart compile js -O$l --no-source-maps -o d.js $p.dart > c.log 2>&1; $r d.js > /tmp/r/$p-dart2js-$l.txt
  for w in main new; do one $p-$w-$l /tmp/bin/$w $p.dart -o o.js -O$l; $r o.js > /tmp/r/$p-$w-$l.txt; echo "$p -O$l $w: $(diff /tmp/r/$p-dart2js-$l.txt /tmp/r/$p-$w-$l.txt | grep -c '^[<>]') lines differ from dart2js"; done
done; done
{ echo "sizes at -O4, main and new, and dart2js"
for p in hello bytes use web; do one $p /tmp/bin/main $p.dart -o a.js -O4; one $p /tmp/bin/new $p.dart -o b.js -O4; dart compile js -O4 --no-source-maps -o d.js $p.dart > c.log 2>&1; echo "$p $(stat -c %s a.js) $(stat -c %s b.js) $(stat -c %s d.js)"; cp a.js /tmp/r/size-$p-main.js; cp b.js /tmp/r/size-$p-new.js; done; } | tee /tmp/r/small-sizes.txt
cd $R; for f in corpus/js/*; do m=$f; [ -d $f ] && m=$f/main.dart; [ -f $m ] || continue
  /tmp/bin/main $m -o /tmp/v/a.js -O4 > /dev/null 2>&1 && /tmp/bin/new $m -o /tmp/v/b.js -O4 > /dev/null 2>&1 || { echo "NC $(basename $f)"; continue; }
  i=-; grep -rqE "js_interop|dart:js|dart:html" $f && i=interop; echo "$(basename $f) $(stat -c %s /tmp/v/a.js) $(stat -c %s /tmp/v/b.js) $i"; done > /tmp/r/sizes.txt
grep -v ^NC /tmp/r/sizes.txt | awk '$4=="-"{n++; if($2!=$3){c++; if(c<9)print "no interop, changed:", $0}} $4=="interop"{m++; a+=$2; b+=$3; r=$3/$2; if(r>x){x=r; w=$0}} END{print n" without interop, "c+0" changed; "m" with interop, "a" -> "b", worst "x" ("w")"}' ; rm -f /tmp/r/*.deps
echo "the tests"; export DARTFORGE_SDK_LIB=${DARTFORGE_SDK_LIB:-$(dirname $(dirname $(readlink -f $(which dart))))/lib}
for t in "-p dartforge-emit-js-production --test native_classes -- --include-ignored" "-p dartforge-emit-js --test changed_sdk" "-p dartforge-emit-js --lib sdk_patches"; do cargo test --locked --release $t > /tmp/r/test.txt 2>&1; echo "TEST exit $? cargo test $t"; cat /tmp/r/test.txt >> /tmp/r/tests.txt; grep -E "^test .*FAILED|panicked|^error|left:|right:|SKIPPED" /tmp/r/test.txt | head -20; done
awk '{print $2-0, $3-0, $1}' /tmp/r/sizes.txt | head -3; echo LAB-DONE
