#!/usr/bin/env bash
# The tests of the packages that the three corrections touch.
set -u; bad=0
t() { cargo test --locked --no-fail-fast "$@" > /tmp/t 2>&1; c=$?; echo "== $* exit $c"; [ $c = 0 ] || bad=1; grep -E '^test .*FAILED|panicked|^error|overflowed' -A6 /tmp/t | cut -c1-700 | head -60; grep -E '^test result' /tmp/t | awk '{p+=$4;f+=$6;i+=$8}END{print p" passed, "f" failed, "i" ignored"}'; }
export DARTFORGE_SDK_LIB=${DARTFORGE_SDK_LIB:-/opt/dart-sdk/lib}
t --release -p dartforge-elements
t --release -p dartforge-emit-js
t --release -p dartforge-cli --features dartforge-cli/native,dartforge-cli/jit
t --release -p dartforge-cli --features dartforge-cli/native,dartforge-cli/jit --test exit_codes -- --include-ignored
t --release -p dartforge-emit-native --lib
exit $bad
