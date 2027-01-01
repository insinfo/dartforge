#!/usr/bin/env bash
# The programs of tests/language that differed in the last round, in every mode of the next one.
set -uo pipefail
git clone -q --depth 1 --branch 3.6.2 --filter=blob:none --sparse https://github.com/dart-lang/sdk.git /tmp/dart
git -C /tmp/dart sparse-checkout set tests/language pkg/expect pkg/async_helper
python3 scripts/run-language-suite.py setup --checkout /tmp/dart --tag 3.6.2 | tail -3
export DARTFORGE_CACHE_DIR=$PWD/target/language-suite/forge-cache
s() { python3 scripts/run-language-suite.py "$@" --jobs 4 --timeout 60 --memory-limit 4 2>&1 | cut -c1-200 | tail -2; }
r() { echo; echo "#### $1"; python3 scripts/run-language-suite.py report "$@" 2>&1 | cut -c1-260 | head -400; }
n="--list .ci-suite/native.txt"; j="--list .ci-suite/js.txt"; c="--list .ci-suite/static.txt"; cat .ci-suite/native.txt .ci-suite/js.txt | sort -u > /tmp/all.txt
s vm --out vm --list /tmp/all.txt; s vm --out vm-asserts --asserts --list /tmp/all.txt; s kernel --out kernel $c; s ddc --out ddc $j
s static --out static $c; r static
s native --stack-trace symbolic --out native $n; r native
s native --out native-stack --list scripts/language-suite-stack.txt; r native-stack
s jit --out jit $n; r jit
DARTFORGE_GC_STRESS=1 s native --stack-trace symbolic --out native-gc $n; r native-gc
for l in 2 4 1 3; do s dart2js --out dart2js-O$l --js-level -O$l $j; s jsprod --out js-O$l --alt dart2js-O$l --js-level -O$l $j; r js-O$l --alt dart2js-O$l; done
s forge --out forge --ref vm-asserts $j; r forge --ref vm-asserts
echo "#### corpus"; ls -d corpus/js/817_* corpus/js/818_*
bash scripts/short-corpus.sh
