#!/usr/bin/env bash
# FE59 and CLI6: the new tests, and the same JavaScript and executables, byte for byte, as without them.
set -uo pipefail
export CARGO_TERM_COLOR=never DARTFORGE_CACHE_DIR=/tmp/cost-cache; bad=0; here=$PWD
git worktree add -q /tmp/base HEAD && (cd /tmp/base && git apply -R "$here/.ci-cost/cli6.diff" && git apply -R "$here/.ci-cost/fe59.diff") || exit 2
mkdir -p /tmp/base/runtime/ddc; cp runtime/ddc/dart_sdk.js /tmp/base/runtime/ddc/
for t in base new; do
  d=/tmp/base; [ $t = new ] && d=$here
  (cd $d && CARGO_TARGET_DIR=/tmp/target-$t cargo build --locked --release -p dartforge-cli -p dartforge-emit-js-production --features dartforge-cli/native,dartforge-cli/jit 2>&1 | grep -E '^error|Finished' -A8 | head -40)
  [ -x /tmp/target-$t/release/dartforge-jsprod ] || exit 2
done
export CARGO_TARGET_DIR=/tmp/target-new
t() { echo "-- $*"; cargo test --locked --release --no-fail-fast "$@" > /tmp/test.txt 2>&1 || bad=1; grep -E '^test |panicked|^error|\.dart: ' -A3 /tmp/test.txt | grep -v '^--' | cut -c1-260 | head -120; }
t -p dartforge-types --test bodies -- enum written_getters
t -p dartforge-analysis --lib -- warning_limit
t -p dartforge-dev --test incremental
t -p dartforge-emit-native --lib -- double_identity
t -p dartforge-emit-js --test changed_sdk --test rejection
t -p dartforge-emit-js-production --bin dartforge-jsprod --test names_of_the_output -- --include-ignored
echo "== what is printed"
for p in enumvalues trivial lints; do for c in base new; do
  b=/tmp/target-$c/release
  $b/dartforge compile-js .ci-cost/$p.dart -o /tmp/o > /tmp/a.txt 2>&1; $b/dartforge-jsprod .ci-cost/$p.dart -o /tmp/o.js > /tmp/b.txt 2>&1; $b/dartforge aot .ci-cost/$p.dart /tmp/o.exe > /tmp/c.txt 2>&1; $b/dartforge run .ci-cost/$p.dart > /dev/null 2> /tmp/d.txt
  echo "$p $c: lines about warnings in development $(grep -ciE 'warning|verifier' /tmp/a.txt), production $(grep -ciE 'warning|verifier' /tmp/b.txt), executable $(grep -ciE 'warning' /tmp/c.txt), run $(grep -ci warning /tmp/d.txt)"
  [ $c = new ] && { grep -E 'Warning|warning' /tmp/a.txt; diff <(grep Warning /tmp/a.txt) <(grep Warning /tmp/b.txt) && diff <(grep Warning /tmp/a.txt) <(grep Warning /tmp/c.txt) && echo "the same three times" || bad=1; }
done; done
echo "== bytes"
same=0; n=0; i=0
for p in $(ls corpus/js/*.dart | awk 'NR%4==0') corpus/js/*/main.dart; do
  n=$((n+1))
  for c in base new; do rm -rf /tmp/dev-$c /tmp/js-$c; mkdir -p /tmp/js-$c; /tmp/target-$c/release/dartforge compile-js $p -o /tmp/dev-$c > /dev/null 2>&1; for o in O1 O4; do rm -f /tmp/js-$c/$o.js; /tmp/target-$c/release/dartforge-jsprod $p -o /tmp/js-$c/$o.js -$o > /dev/null 2>&1; done; done
  [ -s /tmp/js-base/O1.js ] || { [ -s /tmp/js-new/O1.js ] && echo "only the new one compiles $p"; n=$((n-1)); continue; }
  if diff -rq /tmp/dev-base /tmp/dev-new > /tmp/d.txt 2>&1 && diff -rq /tmp/js-base /tmp/js-new >> /tmp/d.txt 2>&1; then same=$((same+1)); else echo "DIFFERS $p"; head -3 /tmp/d.txt; bad=1; fi
done
echo "JavaScript: $same of $n programs the same"
same=0; n=0
for p in .ci-cost/enumvalues.dart .ci-cost/lints.dart .ci-cost/sort.dart bench/http/server.dart $(ls corpus/native/*.dart | awk 'NR%40==0'); do
  n=$((n+1)); for c in base new; do for m in "" --optimize; do rm -f /tmp/x$c$m; /tmp/target-$c/release/dartforge aot $p /tmp/x$c$m $m > /dev/null 2>&1; done; done
  if cmp /tmp/xbase /tmp/xnew && cmp /tmp/xbase--optimize /tmp/xnew--optimize; then same=$((same+1)); else echo "DIFFERS $p"; bad=1; fi
done
echo "executables: $same of $n programs the same"
echo "== sort (s of processor, 5 rounds, base then new; with and without --optimize)"
for m in "" --optimize; do for c in base new; do /tmp/target-$c/release/dartforge aot .ci-cost/sort.dart /tmp/s$c $m > /dev/null 2>&1; done; cmp /tmp/sbase /tmp/snew && echo "same bytes"; [ "$(/tmp/sbase 500)" = "$(/tmp/snew 500)" ] || { echo "the output of sort differs"; bad=1; }
for i in 1 2 3 4 5; do for c in base new; do s=$( { TIMEFORMAT=%U; time /tmp/s$c 60000 > /dev/null; } 2>&1 ); echo -n "$c $s  "; done; done; echo; done
echo "== processor time of 20 compilations (s): base new base new"
for c in base new base new; do s=$( { TIMEFORMAT=%U; time for i in $(seq 20); do /tmp/target-$c/release/dartforge-jsprod corpus/js/716_enum_values_are_constant/main.dart -o /tmp/o.js > /dev/null 2>&1; /tmp/target-$c/release/dartforge compile-js corpus/js/716_enum_values_are_constant/main.dart -o /tmp/o > /dev/null 2>&1; done; } 2>&1 ); echo "$c $s"; done
exit $bad
