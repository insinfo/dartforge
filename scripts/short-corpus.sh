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
done
# Only on this branch: the static part of the official suite.
git clone -q --depth 1 --branch 3.6.2 --filter=blob:none --sparse https://github.com/dart-lang/sdk.git /tmp/dart || exit 2
git -C /tmp/dart sparse-checkout set tests/language pkg/expect pkg/async_helper || exit 2
python3 scripts/run-language-suite.py setup --checkout /tmp/dart --tag 3.6.2 | tail -3
export DARTFORGE_HEAP_MAX_MB=256
( cd target/language-suite; cat list-language-multi.txt list-language-static.txt > part-static.txt; mkdir -p results
python3 - <<'P'
import json
ok = set(open('../../.short-static-accepted').read().split())
json.dump({t: {"code": 0 if t in ok else 254, "out": "", "err": "", "errors": []} for t in open('part-static.txt').read().split()}, open('results/kernel.json', 'w'))
P
)
python3 scripts/run-language-suite.py static --out static --list target/language-suite/part-static.txt --jobs 4 --timeout 60 --memory-limit 4 | tail -3 | cut -c1-300
cp target/language-suite/results/static.json short-reports/
python3 - <<'P'
import json
ok = set(open('.short-static-accepted').read().split()); r = json.load(open('short-reports/static.json'))
for t in sorted(r):
    c = r[t]["code"]
    if c not in (0, 1) or (c == 0) != (t in ok):
        print("STATIC", t[15:], c, "accepted" if t in ok else "refused", "by the CFE |", r[t]["err"][:220].replace("\n", " "))
P
exit $bad
