#!/usr/bin/env bash
# The tests of the crates that the lot changes.
bad=0
for t in "-p dartforge-emit-js --test rejection" "-p dartforge-types" "-p dartforge-frontend --lib" "-p dartforge-elements" "-p dartforge-dev" "-p dartforge-analysis" "-p dartforge-emit-native --features embedded-llvm --lib" "-p dartforge-runtime --test ownership"; do
  echo "-- $t"; cargo test --locked --release --no-fail-fast $t > /tmp/t.txt 2>&1 || bad=1
  grep -E '^test result|FAILED|panicked|^error|^warning' -A12 /tmp/t.txt | grep -vE '^--|\.\.\. ok$|^$|^running|Running' | cut -c1-400 | head -120
done
exit $bad
