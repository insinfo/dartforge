. target/tmp-macrust/ms/env.sh
J=target/tmp-macrust/h7/j234; cd $J; M=target/tmp-main; B=$M/bin/$B7/dartforge-jsprod; P=$M/src-$B7/crates/emit_js_production/tests/programs; export DARTFORGE_CACHE_DIR=$J/n/cache7; mkdir -p n/s7
while read n h Q; do Q=$(eval echo $Q); m=--minify; [ $n = native_object_text ] && m=--no-minify
  [ -f n/s7/$n.d2j.js ] || dart compile js -O2 $m --no-source-maps $Q/$n.dart -o n/s7/$n.d2j.js > /dev/null 2>&1; node -r $Q/$h.cjs n/s7/$n.d2j.js 2>&1 | grep -v '^constructor read' > n/s7/$n.ref
  for l in 1 2 3 4; do for s in 0 1; do DARTFORGE_JSPROD_SSA=$s $B $Q/$n.dart -o n/s7/$n.$l.js -O$l --sdk $J/sim7/lib > n/s7/$n.$l.log 2>&1 || head -3 n/s7/$n.$l.log
    node -r $Q/$h.cjs n/s7/$n.$l.js > n/s7/$n.$l.out 2>&1; echo "$n O$l ssa$s diff $(grep -v '^constructor read' n/s7/$n.$l.out | diff n/s7/$n.ref - | grep -c '^[<>]') $(grep 'constructor read\|no tags' n/s7/$n.$l.out | head -1)"; done; done
done <<'L'
native_classes native_classes $P
native_classes_fonts native_classes_fonts $P
native_object_text native_object_text $P
native_classes_late native_classes_late $J/t
L
