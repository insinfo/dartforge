#!/usr/bin/env bash
# One binary for each layer; every program with the development and the production compiler.
set -uo pipefail
export CARGO_TERM_COLOR=never DARTFORGE_CACHE_DIR=/tmp/layers-cache CARGO_TARGET_DIR=/tmp/target-layers; bad=0
git clone -q --depth 1 --branch 3.6.2 --filter=blob:none --sparse https://github.com/dart-lang/sdk.git /tmp/dart
git -C /tmp/dart sparse-checkout set tests/language pkg/expect pkg/async_helper
python3 scripts/run-language-suite.py setup --checkout /tmp/dart --tag 3.6.2 | tail -3
S=$PWD/target/language-suite/sdk; pk=$S/.dart_tool/package_config.json; echo "packages: $pk"
one() { # the layer
  cargo build --locked --release -p dartforge-cli -p dartforge-emit-js-production 2>&1 | grep -E '^(error|warning)|Finished' -A12 | head -60
  while read -r want p; do
    f=$S/tests/language/$p.dart; rm -rf /tmp/o /tmp/o.js; s=
    timeout 60 /tmp/target-layers/release/dartforge compile-js $f -o /tmp/o --packages $pk > /tmp/c.txt 2>&1
    if [ $? = 0 ]; then timeout 20 node /tmp/o/main.mjs > /tmp/r.txt 2>&1; s="dev run $?"; else s="dev refused: $(grep -m1 -oE 'Error: .*' /tmp/c.txt | cut -c1-90)"; fi
    timeout 60 /tmp/target-layers/release/dartforge-jsprod $f -o /tmp/o.js --packages $pk > /tmp/c.txt 2>&1
    if [ $? = 0 ]; then timeout 20 node /tmp/o.js > /tmp/r.txt 2>&1; q=$?; s="$s | prod run $q"; [ $q = 0 ] || s="$s $(grep -m1 Error /tmp/r.txt | cut -c1-90)"; else s="$s | prod refused"; fi
    ok=NO; case "$want $s" in refused*"dev refused"*"prod refused"*) ok=ok;; runs*"dev run 0 | prod run 0"*) ok=ok;; esac
    echo "LAYER $1 $ok $want $p | $s"
  done < .ci-layers/programs.txt
}
one lot
for d in .ci-layers/*.diff; do git apply --whitespace=nowarn $d || exit 2; one $(basename $d .diff); done
