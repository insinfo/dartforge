# go.sh SHA: the programs of native_classes.rs with the binary of main SHA, at each level, with and without the SSA
cd "$(dirname "$0")"; . ../env.sh; P=p/crates/emit_js_production/tests/programs; B=$1; J=../../tmp-main/bin/$B/dartforge-jsprod; O=o-$B; mkdir -p $O; export DARTFORGE_CACHE_DIR=$PWD/cache
lim() { perl -e 'alarm 150; exec @ARGV' "$@"; }
while read n s c x; do for l in 1 2 3 4; do for ssa in 0 1; do t=$O/$n-$l$ssa
DARTFORGE_JSPROD_SSA=$ssa lim $J $P/$s -O$l -o $t.js > $O/log 2>&1 || { echo "$n -O$l ssa=$ssa not compiled"; head -c 400 $O/log; continue; }
lim $NODE -r ./$P/$c $t.js > $t.out 2>&1
f="^$"; [ $n = page ] && [ $l = 4 ] && f="^range "; [ $n = page ] && [ $ssa = 1 ] && f="$f|^changed "
if d=$(diff <(grep -Ev "$f" $x) <(grep -Ev "$f" $t.out)); then echo "$n -O$l ssa=$ssa ok $(grep -Evc "$f" $t.out)"; else echo "$n -O$l ssa=$ssa DIFF"; echo "$d" | head -12; fi; done; done; done <<L
classes native_classes.dart native_classes.cjs ref/classes-3.6.2-1
fonts native_classes_fonts.dart native_classes_fonts.cjs ref/fonts-3.6.2-1
page foreign_page.dart foreign_page.cjs ref/page-3.6.2-1
lists foreign_lists.dart foreign_lists.cjs ref/lists-3.6.2-4
host host_objects.dart host_objects.cjs $P/host_objects.txt
values foreign_values/main.dart foreign_values/prelude.cjs ref/values-3.6.2-1
L
