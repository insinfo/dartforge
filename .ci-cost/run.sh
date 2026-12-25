#!/usr/bin/env bash
# The tests of symbolic stack traces on Linux (N155, N161), in development and production, with each exception protocol.
set -uo pipefail
export CARGO_TERM_COLOR=never DARTFORGE_CACHE_DIR=/tmp/cost-cache; bad=0
t() { cargo test --locked --release --no-fail-fast "$@" 2>&1 | grep -E '^test |panicked|^error' -A6 | head -60; [ "${PIPESTATUS[0]}" = 0 ] || bad=1; }
t -p dartforge-emit-native --features embedded-llvm --lib -- --include-ignored icf_tests
t -p dartforge-cli --features native,jit --test symbolic_stack_trace --test debugging -- --include-ignored
exit $bad
