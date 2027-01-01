#!/usr/bin/env bash
# Each commit of the change, in order: it applies and it compiles, tests included.
set -uo pipefail
cd "$(dirname "$0")/.."
bad=0
for d in .check-commits/*.diff; do
  git apply "$d" || { echo "DOES NOT APPLY $d"; exit 1; }
  if cargo check --locked --workspace --all-targets --features dartforge-emit-native/embedded-llvm,dartforge-cli/native,dartforge-cli/jit > check.log 2>&1; then echo "ok   $d, $(grep -c '^warning' check.log) warning line(s)"; else echo "FAIL $d"; grep -A12 '^error' check.log | head -60; bad=1; fi
done
exit $bad
