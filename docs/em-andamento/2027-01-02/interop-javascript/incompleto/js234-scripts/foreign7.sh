# foreign.sh: the programs with objects of another window, the published compiler with the new runtime texts
. target/tmp-macrust/ms/env.sh
J=target/tmp-macrust/h7/j234; cd $J; M=target/tmp-main; B=$M/bin/$B7/dartforge-jsprod; P=$M/src-$B7/crates/emit_js_production/tests/programs; F=target/tmp-fuzz/conf/ref; export DARTFORGE_CACHE_DIR=$J/n/cache7
sed 's/^globalThis.requestAnimationFrame = /Object.setPrototypeOf(globalThis, Window.prototype);\n&/' $P/foreign_page.cjs > f/foreign_page.cjs; grep -c setPrototypeOf f/foreign_page.cjs
while read n s c x; do for l in 1 2 3 4; do for a in 0 1; do t=f/$n-$l$a
DARTFORGE_JSPROD_SSA=$a $B $P/$s -O$l --sdk $J/sim7/lib -o $t.js > $t.log 2>&1 || { echo "$n O$l not compiled"; head -c 300 $t.log; continue; }
node -r $c $t.js > $t.out 2>&1
f='^$'; [ $n = page ] && [ $l = 4 ] && f='^range '; [ $n = page ] && [ $a = 1 ] && f="$f|^changed "
grep -Ev "$f" $x > f/a; grep -Ev "$f" $t.out > f/b; echo "$n O$l ssa$a diff $(diff f/a f/b | grep -c '^[<>]') of $(wc -l < f/a)"; done; done; done <<L
page foreign_page.dart $J/f/foreign_page.cjs $F/page-3.6.2-1
lists foreign_lists.dart $P/foreign_lists.cjs $F/lists-3.6.2-4
host host_objects.dart $P/host_objects.cjs $P/host_objects.txt
values foreign_values/main.dart $P/foreign_values/prelude.cjs $F/values-3.6.2-1
L
