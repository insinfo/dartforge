#!/usr/bin/env bash
# base: main; mid: with the texts (N154); new: also without folding under symbolic traces (N155).
set -uo pipefail
export CARGO_TERM_COLOR=never
bad=0; here=$PWD; export DARTFORGE_CACHE_DIR=/tmp/cost-cache; mkdir -p /tmp/cost
sudo apt-get update -qq; sudo apt-get install -y -qq valgrind > /dev/null
git worktree add -q /tmp/base HEAD^; git worktree add -q /tmp/mid HEAD^; (cd /tmp/mid && git apply "$here/.ci-cost/n154.diff") || exit 2
for t in base mid new; do
  d=/tmp/$t; [ $t = new ] && d=$here
  (cd $d && CARGO_TARGET_DIR=/tmp/target-$t cargo build --locked --release -p dartforge-cli --features native,jit 2>&1 | grep -E '^(error|warning: unused)|Finished' -A8 | head -40)
  f=/tmp/target-$t/release/dartforge; [ -x $f ] || exit 2; mkdir -p /tmp/cost/$t
  $f aot .ci-cost/hello.dart /tmp/cost/$t/hello --optimize > /tmp/log 2>&1 || { tail -5 /tmp/log; bad=1; }
  $f aot .ci-cost/hello.dart /tmp/cost/$t/hello-sym --optimize --stack-trace symbolic > /tmp/log 2>&1 || { tail -5 /tmp/log; bad=1; }
  $f aot .ci-cost/checks.dart /tmp/cost/$t/checks --optimize > /tmp/log 2>&1 || { tail -5 /tmp/log; bad=1; }
  $f aot bench/http/server.dart /tmp/cost/$t/server --optimize > /tmp/log 2>&1 || { tail -5 /tmp/log; bad=1; }
  $f aot bench/http/server.dart /tmp/cost/$t/server-sym --optimize --stack-trace symbolic > /tmp/log 2>&1 || { tail -5 /tmp/log; bad=1; }
done
echo "== bytes: base mid new"
for p in hello hello-sym checks server server-sym; do echo "$p $(for t in base mid new; do stat -c %s /tmp/cost/$t/$p; done | tr '\n' ' ')"; done
echo "== default executables of mid and new are the same file"; for p in hello checks server; do cmp /tmp/cost/mid/$p /tmp/cost/new/$p && echo "$p same"; done
echo "== instructions: base new"
for c in none int double bool generic list covariant concat; do
  echo "$c $(for t in base new; do valgrind --tool=none --log-file=/dev/null true; valgrind --tool=callgrind --callgrind-out-file=/tmp/cg.$t.$c /tmp/cost/$t/checks $c 2>&1 >/dev/null | sed -n 's/.*Collected : //p'; done | tr '\n' ' ')"
done
for c in int double bool generic list covariant; do for t in base new; do echo "-- $c $t"; callgrind_annotate /tmp/cg.$t.$c 2>/dev/null | grep -E "unbox|rti_as|type_error|test_without" | head -4; done; done
n=/tmp/target-new/release; f=$n/dartforge; p=corpus/native/715_text_of_failed_conversions.dart; dart run $p > /tmp/vm.txt
echo "== 715 in each mode"
try() { local name=$1; shift; "$@" > /tmp/out.txt 2>&1; cmp -s /tmp/vm.txt /tmp/out.txt && echo "$name ok" || { echo "$name DIFFERS"; diff /tmp/vm.txt /tmp/out.txt | head -20; bad=1; }; }
$f aot $p /tmp/dev > /tmp/log 2>&1 || tail -5 /tmp/log; try development /tmp/dev
$f aot $p /tmp/prod --optimize > /tmp/log 2>&1 || tail -5 /tmp/log; try production /tmp/prod; try 'production, stress' env DARTFORGE_GC_STRESS=1 /tmp/prod; try 'development, stress' env DARTFORGE_GC_STRESS=1 /tmp/dev
$f aot $p /tmp/table --optimize --exceptions tables > /tmp/log 2>&1 || tail -5 /tmp/log; try tables /tmp/table
DARTFORGE_MEMORY=arc $f aot $p /tmp/arc --optimize > /tmp/log 2>&1 || tail -5 /tmp/log; try arc env DARTFORGE_MEMORY=arc DARTFORGE_ARC_CHECK=1 /tmp/arc
try jit $f run $p
echo "== a cast stream that fails"; $f aot .ci-cost/up73.dart /tmp/up73 --optimize > /tmp/log 2>&1 || tail -5 /tmp/log; timeout 20 /tmp/up73 2>&1 | head -8
echo "== tests"
export CARGO_TARGET_DIR=/tmp/target-new
t() { cargo test --locked --release --no-fail-fast "$@" 2>&1 | grep -E '^test .*FAILED|^test result|panicked|^error' -A3 | head -40; [ "${PIPESTATUS[0]}" = 0 ] || bad=1; }
t -p dartforge-runtime; t -p dartforge-emit-native --features embedded-llvm --lib -- --include-ignored icf_tests null_assert linker_
t -p dartforge-cli --features native,jit --test symbolic_stack_trace -- --include-ignored
exit $bad
