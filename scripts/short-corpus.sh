#!/usr/bin/env bash
# short-corpus.sh: the programs of corpus/js and corpus/native that the last
# commit adds or changes, and those that the file .short-programs names (one
# prefix per word, such as 478), against the Dart VM: development and
# production at -O1 to -O4, with and without SSA, and the executable, plain,
# under --gc-stress and in the JIT. Minutes instead of the hours of the whole
# corpus, so that a long proof does not fail for a new program.
#
# The binaries come from target/release; the reports stay in short-reports/.
set -uo pipefail
cd "$(dirname "$0")/.."
export DARTFORGE_BIN=$PWD/target/release/dartforge
harness=$PWD/target/release/dartforge-differential
work=$(mktemp -d); reports=short-reports; rm -rf ./short-reports; mkdir -p "$reports" "$work/js" "$work/native"
changed=$(git diff --name-only --diff-filter=d HEAD^ HEAD -- corpus/js corpus/native | cut -d/ -f2,3)
for entry in $changed; do
  # A program is NN_name.dart with NN_name.*, or the directory NN_name.
  suite=${entry%%/*}; name=${entry#*/}; name=${name%%.*}
  for f in "corpus/$suite/$name" "corpus/$suite/$name".*; do [ -e "$f" ] && cp -R "$f" "$work/$suite/"; done
done
if [ -f .short-programs ]; then
  for prefix in $(cat .short-programs); do
    found=0
    for f in corpus/js/"$prefix"_* corpus/native/"$prefix"_*; do
      [ -e "$f" ] || continue
      found=1; suite=${f#corpus/}; cp -R "$f" "$work/${suite%%/*}/"
    done
    [ "$found" = 1 ] || { echo "no program starts with ${prefix}_"; exit 2; }
  done
fi
js=$(find "$work/js" -mindepth 1 -maxdepth 1 | wc -l); native=$(find "$work/native" -mindepth 1 -maxdepth 1 | wc -l)
echo "programs: $((js)) files of corpus/js, $((native)) of corpus/native"
[ $((js + native)) -gt 0 ] || { echo "nothing to run"; exit 2; }
bad=0
# run <title> <accepts known native failures: 0|1> <arguments>...
run() {
  local title=$1 known=$2 code=0 out; shift 2; out="$reports/$title.txt"
  "$harness" "$@" --jobs 4 --quiet > "$out" 2> "$reports/$title.progress.txt" || code=$?
  echo "== $title: exit $code"
  if ! grep -E '^(DartForge |JIT × AOT|FAIL|PROD!|DEV!|DARTFAIL|DART!|DDC!)|DDC≠VM' "$out" | cut -c1-300; then
    tail -40 "$out" "$reports/$title.progress.txt"; bad=1; return
  fi
  if [ "$known" = 1 ]; then
    [ "$code" -le 1 ] && sh scripts/check-native-report.sh "$out" || bad=1
  elif [ "$code" != 0 ]; then bad=1; fi
}
if [ $((js)) -gt 0 ]; then
  for level in 1 2 3 4; do for ssa in 0 1; do
    export DARTFORGE_JSPROD_SSA=$ssa DARTFORGE_JSPROD_SSA_VERIFY=$ssa
    run "js-O$level-ssa$ssa" 0 --production --level "$level" --corpus "$work/js"
  done; done
  unset DARTFORGE_JSPROD_SSA DARTFORGE_JSPROD_SSA_VERIFY
fi
for suite in js native; do
  [ -n "$(ls -A "$work/$suite")" ] || continue
  run "native-$suite" 1 --native --corpus "$work/$suite"
  run "gc-stress-$suite" 1 --native --gc-stress --exec-limit 120 --corpus "$work/$suite"
  run "jit-$suite" 1 --jit-aot --corpus "$work/$suite"
  # What users ship: some passes and object layouts exist only there.
  run "optimized-$suite" 1 --native --optimize --exec-limit 120 --corpus "$work/$suite"
  run "optimized-gc-stress-$suite" 1 --native --optimize --gc-stress --exec-limit 120 --corpus "$work/$suite"
done
# The lists of the runtime alone, in every shape and memory mode.
cargo test --release --locked -p dartforge-runtime --lib lists > "$reports/lists.txt" 2>&1 || bad=1
grep -E '^(test |error|warning: unused)|panicked|left:|right:' "$reports/lists.txt" | cut -c1-300
for suite in js native; do
  [ -n "$(ls -A "$work/$suite")" ] && DARTFORGE_MEMORY=arc DARTFORGE_ARC_CHECK=1 run "arc-$suite" 1 --native --exec-limit 120 --corpus "$work/$suite"
done
# The programs of the list lengths, with their written output.
for p in crates/cli/tests/fixtures/lengths_*.dart; do
  n=$(basename "$p" .dart)
  for o in "" "--optimize" "--memory=arc" "--memory=arc --optimize"; do
    "$DARTFORGE_BIN" compile-native "$p" $o -o "$work/p" > "$reports/$n.log" 2>&1 || { echo "== $n [$o]: does not compile"; tail -5 "$reports/$n.log"; bad=1; continue; }
    for stress in 0 1; do
      if DARTFORGE_GC_STRESS=$stress "$work/p" 2>&1 | cmp - "${p%.dart}.txt"; then echo "== $n [$o] gc-stress=$stress: ok"; else echo "== $n [$o] gc-stress=$stress: DIFFERENT"; bad=1; fi
    done
  done
  for stress in 0 1; do
    if DARTFORGE_GC_STRESS=$stress "$DARTFORGE_BIN" run "$p" 2>&1 | cmp - "${p%.dart}.txt"; then echo "== $n [JIT] gc-stress=$stress: ok"; else echo "== $n [JIT] gc-stress=$stress: DIFFERENT"; bad=1; fi
  done
done
exit $bad
