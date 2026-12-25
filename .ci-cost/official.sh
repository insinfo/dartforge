#!/usr/bin/env bash
# tests/lib/isolate and tests/lib/async of the SDK 3.6.2: the VM, and the executables of mid and new.
set -uo pipefail
git clone -q --depth 1 --branch 3.6.2 --filter=blob:none --sparse https://github.com/dart-lang/sdk.git /tmp/dart
git -C /tmp/dart sparse-checkout set tests/lib tests/language pkg/expect pkg/async_helper
export DARTFORGE_LANG_WORK=/tmp/lang; S="python3 scripts/run-language-suite.py"; L="--jobs 4 --timeout 60 --list .ci-cost/iso.txt"
$S setup --checkout /tmp/dart --tag 3.6.2 --suites lib 2>&1 | tail -5
$S vm $L --out isovm 2>&1 | tail -4
for t in base mid new; do FORGE=/tmp/target-$t/release/dartforge DARTFORGE_CACHE_DIR=/tmp/cache-$t $S native $L --ref isovm --out iso-$t 2>&1 | tail -3; done
echo "== base against mid"; $S compare --native --ref isovm iso-base iso-mid 2>&1 | tail -40
echo "== mid against new"; $S compare --native --ref isovm iso-mid iso-new 2>&1 | tail -60
echo "== what still differs"; $S report iso-new --ref isovm 2>&1 | cut -c1-400 | tail -150
echo OFFICIAL-DONE
