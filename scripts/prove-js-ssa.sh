#!/bin/bash
# The proof of the SSA pipeline of the production JavaScript compiler
# (docs/JS-IR-E-INFERENCIA.md), with the pipeline on (DARTFORGE_JSPROD_SSA=1) and
# its graph verifier on.
#
#   scripts/prove-js-ssa.sh [PROGRAMS] [PROGRAMS_PER_DEFECT]
#
# 1. the JavaScript corpus at -O2, -O3 and -O4: the programs that fail must be
#    those that fail with the pipeline off;
# 2. PROGRAMS (400) random programs, Dart VM against pipeline on and off;
# 3. with PROGRAMS_PER_DEFECT, a compiler for each defect put in on purpose
#    (scripts/mutate-js-ssa.py): every one must be seen by the random programs;
# 4. with NGX_NEXT=<checkout of ngx_next>, its browser flows in the two modes.
#
# DART_SDK is the SDK 3.6.2; `node` comes from PATH. SEED changes the programs.
set -u
cd "$(dirname "$0")/.."
: "${DART_SDK:?the Dart SDK 3.6.2}"
export DARTFORGE_DART_SDK=${DARTFORGE_DART_SDK:-$DART_SDK} DARTFORGE_SDK_LIB=${DARTFORGE_SDK_LIB:-$DART_SDK/lib}
target=${CARGO_TARGET_DIR:-$PWD/target}
out=$target/js-ssa-proof
bin=$target/release
jobs=${JOBS:-4}
status=0
mkdir -p "$out"
# Without the graph verifier this proves nothing: a graph that breaks a rule may
# still print what the VM prints.
if [ "${DARTFORGE_JSPROD_SSA_VERIFY-1}" != 1 ]; then
  echo "prove-js-ssa.sh: DARTFORGE_JSPROD_SSA_VERIFY=$DARTFORGE_JSPROD_SSA_VERIFY turns the graph verifier off" >&2
  exit 1
fi
export DARTFORGE_JSPROD_SSA_VERIFY=1
packages=(-p dartforge-cli -p dartforge-emit-js-production -p dartforge-differential)

cargo build --release --locked -j "$jobs" "${packages[@]}" || exit 1

for level in 2 3 4; do
  for on in 1 0; do
    DARTFORGE_BIN=$bin/dartforge DARTFORGE_JSPROD_SSA=$on "$bin/dartforge-differential" \
      --production --level $level --jobs "$jobs" --quiet > "$out/corpus$level.$on.log" 2>&1
    grep -a "PROD!\|DEV!\|DARTFORGE!\|^FAIL" "$out/corpus$level.$on.log" | sort > "$out/corpus$level.$on.txt"
  done
  grep -a "DartForge production" "$out/corpus$level.1.log" | cut -c1-60
  grep -qa "DartForge production" "$out/corpus$level.1.log" &&
    cmp "$out/corpus$level.0.txt" "$out/corpus$level.1.txt" || { echo "corpus -O$level: DIFFERS"; status=1; }
done

python3 scripts/fuzz-js-ssa.py --bin "$bin" --out "$out/programs" --jobs "$jobs" \
  --seed "${SEED:-40000}" --count "${1:-400}" || status=1

if [ "${2:-0}" -gt 0 ]; then
  python3 scripts/mutate-js-ssa.py --out "$out/defects" --jobs "$jobs" --count "$2" || status=1
fi

if [ -n "${NGX_NEXT:-}" ]; then
  for mode in dev prod; do
    (cd "$NGX_NEXT/e2e" && DARTFORGE_BIN=$bin DARTFORGE_JSPROD_SSA=1 \
      "$DART_SDK/bin/dart" run bin/run.dart --compiler dartforge --mode $mode) > "$out/e2e_$mode.log" 2>&1 ||
      { echo "e2e $mode: FAILED"; status=1; }
    tail -1 "$out/e2e_$mode.log"
  done
fi
[ $status = 0 ] && echo "SSA: proved" || echo "SSA: NOT proved"
exit $status
