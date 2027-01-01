#!/usr/bin/env bash
bad=0; export CARGO_TERM_COLOR=never
p="-p dartforge-dev -p dartforge-elements -p dartforge-emit-js -p dartforge-lsp -p dartforge-parity -p dartforge-cli -p dartforge-emit-js-production -p dartforge-differential"
cargo check --locked $p --all-targets --features dartforge-cli/native,dartforge-cli/jit > /tmp/c.txt 2>&1 && echo "fe66 by itself compiles ($(grep -c '^warning' /tmp/c.txt) warnings)" || { bad=1; echo "fe66 by itself FAILED"; }
grep -E '^(error|warning)' -A9 /tmp/c.txt | head -60
git apply --whitespace=nowarn .ci-fe66/rest.diff || exit 2
cargo test --locked --release --no-fail-fast -p dartforge-elements -p dartforge-build -p dartforge-macros-host -p dartforge-cli -p dartforge-differential > /tmp/t.txt 2>&1 || bad=1
grep -E 'FAILED|panicked|^error' -A12 /tmp/t.txt | cut -c1-400 | head -80; grep '^test result' /tmp/t.txt | awk '{p+=$4;f+=$6;i+=$8} END {print "the lot:", p, "passed", f, "failed", i, "ignored"}'
curl -sSfL --retry 3 -o /tmp/d14.zip https://storage.googleapis.com/dart-archive/channels/stable/release/3.14.5/sdk/dartsdk-linux-x64-release.zip && mkdir -p /tmp/d14 /tmp/mx && unzip -q /tmp/d14.zip -d /tmp/d14 || exit 3
cargo build --locked --release -p dartforge-cli 2>&1 | tail -1
python3 .ci-fe66/matrix.py /tmp/mx dart362=/opt/dart-sdk/bin/dart dart314=/tmp/d14/dart-sdk/bin/dart lot=$PWD/target/release/dartforge | cut -c1-360 || bad=1
exit $bad
