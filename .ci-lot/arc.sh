#!/usr/bin/env bash
# The ARC cases on main (HEAD^) and with the three corrections, in every memory mode: an ordinary run, the audit, a collection per allocation, and both.
set -u; git worktree add -q /tmp/w HEAD; cd /tmp/w; export CARGO_TARGET_DIR=/tmp/wt; cp -R corpus/native /tmp/cases; bad=0
b() { cargo build --locked --release -p dartforge-cli --features dartforge-cli/native > /tmp/c 2>&1 || { grep '^error' -A12 /tmp/c | head -40; exit 1; }
  rm -rf /tmp/v; mkdir -p /tmp/v /tmp/x/$1; cp /tmp/wt/release/dartforge /tmp/v/; cp -R native_sdk /tmp/v/; echo "== built $1"; export DARTFORGE_NATIVE_SDK=/tmp/v/native_sdk
  for p in $(ls /tmp/cases/{821,945,647,648,649,650,651}_*.dart); do date +%T; n=$(basename $p .dart); [ -f /tmp/$n.vm ] || dart run $p > /tmp/$n.vm 2>/tmp/$n.err
    for o in "" --optimize; do for g in arc tracing; do m=; [ $g = arc ] && m="--memory arc"; x=/tmp/x/$1/$n$o.$g; /tmp/v/dartforge aot $p $x $m $o > /tmp/c 2>&1 || { echo "$1 $n $g $o: $(tail -1 /tmp/c | cut -c1-200)"; fail $1; continue; }
      for e in A=1 DARTFORGE_ARC_CHECK=1 DARTFORGE_GC_STRESS=1 "DARTFORGE_GC_STRESS=1 DARTFORGE_ARC_CHECK=1"; do [ $g = tracing ] && case $e in *ARC*) continue;; esac; f=0; why=
        for k in 1 2; do env $e timeout 120 $x > /tmp/o 2>/tmp/e < /dev/null; r=$?; cmp -s /tmp/o /tmp/$n.vm || { f=$((f+1)); why="exit $r $(grep -m1 -E 'bug|panicked|xception' /tmp/e | cut -c1-120) $(diff /tmp/o /tmp/$n.vm | head -3 | tr '\n' ' ' | cut -c1-120)"; }; done
        [ $f = 0 ] || { echo "$1 ${n:0:3} $g $o [$e]: $f of 2 differ; $why"; fail $1; }; done; done; done; done; echo "== ran $1"; }
fail() { [ $1 = base ] || bad=1; }
grep -q "mut holders" crates/runtime/src/heap.rs || { echo "the correction is not here"; exit 1; }
b fixed
cargo test --locked --release -p dartforge-runtime --features default -- ephemeron weak > /tmp/t 2>&1; echo "runtime tests exit $?"; grep -E '^test result|FAILED|panicked|^error' /tmp/t | head -20; grep -q FAILED /tmp/t && bad=1
cargo test --locked --release -p dartforge-emit-native --lib -- --ignored dump_selected_sdk_baseline > /tmp/t 2>&1; echo "baseline exit $?"; grep -E '^test result|panicked|^error' /tmp/t | head; grep -q FAILED /tmp/t && bad=1
git checkout -q -f HEAD^; b base
exit $bad
