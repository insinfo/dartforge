# irsame.sh SHA1 SHA2 FILE...: the IR of an executable from both binaries, with both memories.
. /Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-perf/env.sh; export PATH=$DARTFORGE_LLVM_DIR/bin:$PATH; B=/Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-main/bin; a=$1; b=$2; shift 2
for f in "$@"; do for m in tracing arc; do for o in "" --optimize; do
x=$($B/$a/dartforge compile-native "$f" --digest --memory $m $o 2>&1 | tail -1); y=$($B/$b/dartforge compile-native "$f" --digest --memory $m $o 2>&1 | tail -1)
[ "$x" = "$y" ] && echo "same $(basename $f) $m $o" || echo "DIFF $(basename $f) $m $o: $x / $y"; done; done; done
