#!/usr/bin/env bash
# The tests that the change may move.
bad=0
for t in "-p dartforge-types" "-p dartforge-emit-js --test rejection" "-p dartforge-analysis" "-p dartforge-cli --test analyze_publication" "-p dartforge-parity"; do
  echo "-- $t"; cargo test --locked --release --no-fail-fast $t > /tmp/t.txt 2>&1 || bad=1
  grep -E '^test result|FAILED|panicked|^error|^warning' -A12 /tmp/t.txt | grep -vE '^--|\.\.\. ok$|^$|^running|Running' | cut -c1-400 | head -120
done
exit $bad
