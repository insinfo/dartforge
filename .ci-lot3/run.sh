#!/usr/bin/env bash
# FE69, N30, FE28, JS28 and FE68: tests, the programs against the VM, and the same output for the corpus.
set -uo pipefail
export CARGO_TERM_COLOR=never DARTFORGE_CACHE_DIR=/tmp/lot3-cache; bad=0; here=$PWD
git worktree add -q /tmp/base HEAD && (cd /tmp/base && git apply -R "$here/.ci-lot3/last.diff") || exit 2
for t in new base; do
  d=/tmp/base; [ $t = new ] && d=$here
  (cd $d && CARGO_TARGET_DIR=/tmp/target-$t cargo build --locked --release -p dartforge-cli -p dartforge-emit-js-production --features dartforge-cli/native,dartforge-cli/jit 2>&1 | grep -E '^(error|warning)|Finished' -A12 | head -80)
  [ -x /tmp/target-$t/release/dartforge ] || exit 2
done
new=/tmp/target-new/release
echo "== the programs against the VM: development JS, production JS, executable, JIT"
for f in .ci-lot3/run/*.dart; do
  n=$(basename $f .dart); [ $n = lib ] && continue
  dart run $f > /tmp/vm.txt 2> /tmp/vm.err; v=$?
  if grep -q 'Error: ' /tmp/vm.err; then
    want=$(grep -oE "$n\.dart:[0-9]+" /tmp/vm.err | sort -u -t: -k2n | cut -d: -f2 | tr '\n' ' ')
    $new/dartforge compile-js $f -o /tmp/o > /tmp/o.txt 2>&1; got=$(grep -oE "$n\.dart:[0-9]+:[0-9]+: Error" /tmp/o.txt | sort -u -t: -k2n | cut -d: -f2 | uniq | tr '\n' ' ')
    echo "$n refused by the VM at: $want| ours: ${got:-NONE}"; [ -n "$got" ] || bad=1; continue
  fi
  s="$n:"; rm -rf /tmp/o /tmp/o.js /tmp/x
  $new/dartforge compile-js $f -o /tmp/o > /tmp/o.txt 2>&1 && node /tmp/o/main.mjs > /tmp/1.txt 2>&1; cmp -s /tmp/vm.txt /tmp/1.txt && s="$s dev" || { s="$s DEV-DIFFERS"; diff /tmp/vm.txt /tmp/1.txt | head -6; head -3 /tmp/o.txt; bad=1; }
  $new/dartforge-jsprod $f -o /tmp/o.js > /tmp/o.txt 2>&1 && node /tmp/o.js > /tmp/2.txt 2>&1; [ -s /tmp/2.txt ] && s="$s prod($(diff /tmp/vm.txt /tmp/2.txt | grep -c '^>') lines differ)"
  $new/dartforge aot $f /tmp/x --optimize > /tmp/o.txt 2>&1 && /tmp/x > /tmp/3.txt 2>&1; cmp -s /tmp/vm.txt /tmp/3.txt && s="$s exe" || { s="$s EXE-DIFFERS"; diff /tmp/vm.txt /tmp/3.txt | head -6; head -3 /tmp/o.txt; bad=1; }
  $new/dartforge run $f > /tmp/4.txt 2>&1; cmp -s /tmp/vm.txt /tmp/4.txt && s="$s jit" || { s="$s JIT-DIFFERS"; diff /tmp/vm.txt /tmp/4.txt | head -6; bad=1; }
  echo "$s"
done
export CARGO_TARGET_DIR=/tmp/target-new
t() { echo "-- $*"; cargo test --locked --release --no-fail-fast "$@" > /tmp/test.txt 2>&1 || bad=1; grep -E '^test result|FAILED|panicked|^error|\.dart: ' -A6 /tmp/test.txt | grep -v '^--' | cut -c1-400 | head -80; }
t -p dartforge-frontend --lib
t -p dartforge-elements
t -p dartforge-types
t -p dartforge-analysis
t -p dartforge-emit-js --test rejection
t -p dartforge-cli --features native,jit --test jit_program --test reload_state -- --include-ignored
t -p dartforge-cli --features native,jit --bins
echo "== the production output of the corpus, base against new, and seconds of processor"
ls corpus/js/*.dart bench/performance/*.dart > /tmp/list.txt; wc -l < /tmp/list.txt
for r in 1 2 3; do for c in base new; do d=$here; [ $c = base ] && d=/tmp/base
  s=$( { TIMEFORMAT=%U; time (cd $d; while read -r p; do /tmp/target-$c/release/dartforge-jsprod $p -o /tmp/p.js > /dev/null 2>&1; echo "$p $? $(sha256sum < /tmp/p.js | cut -c1-16)"; rm -f /tmp/p.js; done < /tmp/list.txt > /tmp/sha-$c.txt 2> /dev/null); } 2>&1 ); echo "$c $s"; done; done
diff /tmp/sha-base.txt /tmp/sha-new.txt | head -20 && cmp /tmp/sha-base.txt /tmp/sha-new.txt && echo "identical"
python3 .ci-lot3/ours.py
exit $bad
