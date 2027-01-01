# The reading of a decoded JSON: `old` has the three switches off; only the JavaScript, the times are taken elsewhere. Then the corpus at -O4 and -O1, old and new: same output, and the sizes.
R=$PWD; mkdir -p /tmp/r /tmp/v; L=$R/.ci-apps/lab; for t in native_classes dynamic_index; do (cd $R; cargo test --release -p dartforge-emit-js-production --test $t --no-fail-fast -- --include-ignored) > /tmp/r/test-$t.txt 2>&1; echo "DIFF-TEST $t exit $?"; grep -E "^test |panicked" /tmp/r/test-$t.txt | sed 's/^/OUTPUT /' | cut -c1-230; grep -A14 panicked /tmp/r/test-$t.txt | sed 's/^/OUTPUT   /' | cut -c1-400 | head -60; done
cd /tmp/v; cp $L/*.dart $L/*.cjs .; J=$R/target/release/dartforge-jsprod
old() { DARTFORGE_JSPROD_PRIMITIVE_TESTS=0 DARTFORGE_JSPROD_DYNAMIC_INDEX=0 DARTFORGE_JSPROD_PRIMITIVE_CASTS=0 $J "$@"; }; new() { $J "$@"; }
dart run case.dart > vm.txt
for p in web plain il case; do for l in 1 2 4; do
  dart compile js -O$l --no-source-maps -o /tmp/r/$p-dart2js-$l.js $p.dart > c.log 2>&1
  for w in old new; do $w $p.dart -o /tmp/r/$p-$w-$l.js -O$l > c.log 2>&1 || { echo "COMPILE $p $w $l"; tail -5 c.log; }; done
  for w in old new dart2js; do { echo 'globalThis.self ??= globalThis;'; cat /tmp/r/$p-$w-$l.js; } > x.js; timeout 120 node x.js > /tmp/r/$p-$w-$l.txt 2>&1; echo "$p-$w-$l $(stat -c %s /tmp/r/$p-$w-$l.js) bytes $(tail -1 /tmp/r/$p-$w-$l.txt | cut -c1-90)"; [ $p = case ] && { cmp -s vm.txt /tmp/r/$p-$w-$l.txt && echo "  the case is right" || { echo "  CASE DIFF"; diff vm.txt /tmp/r/$p-$w-$l.txt | head -8; }; }; done; done; done
new web.dart -o /tmp/r/web-readable.js -O4 --no-minify > /dev/null 2>&1
cd $R; for f in corpus/js/*; do m=$f; [ -d $f ] && m=$f/main.dart; [ -f $m ] || continue
  for l in 1 4; do old $m -o /tmp/v/a$l.js -O$l > /dev/null 2>&1 && new $m -o /tmp/v/b$l.js -O$l > /dev/null 2>&1 || { echo "NC $(basename $f) $l"; continue; }
    for w in a b; do { echo 'globalThis.self ??= globalThis;'; cat /tmp/v/$w$l.js; } > /tmp/v/$w.cjs; timeout 30 node /tmp/v/$w.cjs > /tmp/v/$w.txt 2>/dev/null; done; cmp -s /tmp/v/a.txt /tmp/v/b.txt || echo "OUTPUT $(basename $f) $l"
  done; [ -f /tmp/v/b4.js ] && echo "$(basename $f) $(stat -c %s /tmp/v/a4.js) $(stat -c %s /tmp/v/b4.js) $(gzip -9c /tmp/v/a4.js | wc -c) $(gzip -9c /tmp/v/b4.js | wc -c)"; rm -f /tmp/v/[ab]?.js; done > /tmp/r/sizes.txt
grep -c ^NC /tmp/r/sizes.txt; grep ^OUTPUT /tmp/r/sizes.txt | head -20; grep -v "^NC\|^OUTPUT" /tmp/r/sizes.txt | awk '{n++; a+=$2; b+=$3; c+=$4; d+=$5; if($3>$2){g++; r=$3-$2; if(r>x){x=r; w=$0}} if($3<$2)s++} END{print n" programs, "a" -> "b", gzip "c" -> "d"; "g+0" grew, "s+0" shrank, worst +"x" ("w")"}'; rm -f /tmp/r/*.deps; echo LAB-DONE
