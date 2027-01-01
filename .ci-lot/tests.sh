#!/usr/bin/env bash
# The tests that the corrections add, and every command that reads Dart over deeply nested sources, with a main thread of 1 MB.
set -u; bad=0
t() { cargo test --locked --no-fail-fast "$@" > /tmp/t 2>&1; c=$?; echo "== $* exit $c"; [ $c = 0 ] || bad=1; grep -E '^test .*FAILED|panicked|^error|overflowed' -A6 /tmp/t | cut -c1-700 | head -40; grep -E '^test result' /tmp/t | awk '{p+=$4;f+=$6;i+=$8}END{print p" passed, "f" failed, "i" ignored"}'; }
export DARTFORGE_SDK_LIB=${DARTFORGE_SDK_LIB:-/opt/dart-sdk/lib}
t --release -p dartforge-emit-js-production --test const_record_cache -- --include-ignored
t -p dartforge-cli --test deep_sources -- --include-ignored
t -p dartforge-lsp --test editor_session
echo "-- the same test of the language server without its correction must fail"
sed -i 's/on_deep_stack(\(dartforge_lsp::[a-z_]*\))/\1()/' crates/lsp/src/main.rs; cargo test --locked -p dartforge-lsp --test editor_session deep > /tmp/t 2>&1 && { echo "it passed"; } || grep -E 'panicked|overflowed|test result' -A2 /tmp/t | cut -c1-400 | head -12; git checkout crates/lsp/src/main.rs
cargo build --locked --release -p dartforge-cli -p dartforge-emit-js-production -p dartforge-lsp --features dartforge-cli/native,dartforge-cli/jit 2>&1 | tail -2
(cd corpus/ngdart && dart pub get > /dev/null && echo "ngdart resolved"); export NG_ROOT=$PWD/corpus/ngdart
timeout 2400 python3 .ci-lot/deep.py target/release 4 '^(compile-js|dev|prod|analyze|format|macros|test|ngx|ng|lsp) ' || bad=1
exit $bad
