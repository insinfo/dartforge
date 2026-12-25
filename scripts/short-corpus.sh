#!/usr/bin/env bash
# This branch only: do the rounds of the production profile close?
set -uo pipefail
cd "$(dirname "$0")/.."
j=$PWD/target/release/dartforge-jsprod; o=$PWD/short-reports; mkdir -p "$o"; bad=0
printf 'Future<int> f() async => 1;\nvoid main() async { print(await f()); }\n' > "$o/a.dart"
for f in "$o/a.dart" corpus/js/408_*.dart crates/emit_js_production/tests/programs/waits.dart; do
  b=$(basename "$f" .dart); dart run "$f" > "$o/$b.vm" 2>&1
  for level in 1 4; do
    c=0; DARTFORGE_JSPROD_FIXES=60 DARTFORGE_JSPROD_TRACE=1 DARTFORGE_JSPROD_DUMP="$o/$b.O$level.txt" "$j" "$f" "-O$level" -o "$o/$b.js" > "$o/$b.O$level.log" 2>&1 || c=$?
    node "$o/$b.js" > "$o/$b.out" 2>&1; same=equal; cmp -s "$o/$b.vm" "$o/$b.out" || same=DIFFERENT
    echo "== $b -O$level: exit $c, $(wc -c < "$o/$b.js") bytes, $same, $(grep -c '\] round' "$o/$b.O$level.log") lines of rounds"
    if grep -q 'did not converge' "$o/$b.O$level.log"; then bad=1; echo NOT PRUNED; head -12 "$o/$b.O$level.log" | cut -c1-240; echo ...; tail -45 "$o/$b.O$level.log" | cut -c1-240; fi
  done
done
cargo test --locked --release --no-fail-fast -p dartforge-emit-js-production --test production_forms --test list_loops --test async_state_machine --test deferred_parts --test pruning_converges -- --include-ignored 2>&1 | grep -E '^test |panicked|lacks|^error' | cut -c1-300 || bad=1
w=$(mktemp -d); cp -R corpus/js/408_* corpus/js/520_* corpus/js/59[78]_* corpus/js/69[0-3]_* "$w/" 2>/dev/null
export DARTFORGE_BIN=$PWD/target/release/dartforge
for level in 1 2 3 4; do for ssa in 0 1; do c=0
  DARTFORGE_JSPROD_SSA=$ssa DARTFORGE_JSPROD_SSA_VERIFY=$ssa ./target/release/dartforge-differential --production --level $level --jobs 4 --quiet --corpus "$w" > "$o/js-O$level-$ssa.txt" 2>&1 || { c=1; bad=1; }
  echo "== corpus -O$level SSA $ssa: exit $c"; grep -E '^(DartForge |FAIL|PROD!|DEV!)' "$o/js-O$level-$ssa.txt" | cut -c1-200
done; done
exit $bad
