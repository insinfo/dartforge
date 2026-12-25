#!/usr/bin/env bash
# probe9.sh: tests.txt and the changed programs (executable, gc-stress, JIT and ARC).
set -uo pipefail
cd "$(dirname "$0")"; P=$PWD; cd ../../..; R=$PWD; F=$R/target/release/dartforge; bad=0; rm -rf /tmp/r /tmp/x; mkdir -p /tmp/r /tmp/x
while read -r args; do [ -n "$args" ] || continue; echo "== cargo test $args"; cargo test --locked --release $args 2>&1 | tail -150 | tee -a /tmp/r/tests.txt | grep -v "\.\.\. ok$" | cut -c1-600; [ "${PIPESTATUS[0]}" = 0 ] || bad=1; done < "$P/tests.txt"
bash scripts/short-corpus.sh || bad=1
mkdir -p /tmp/arc; for f in $(git diff --name-only --diff-filter=d HEAD^ HEAD -- corpus/native); do cp "$f" /tmp/arc/; done
DARTFORGE_MEMORY=arc DARTFORGE_ARC_CHECK=1 $R/target/release/dartforge-differential --native --corpus /tmp/arc --jobs 4 --quiet > /tmp/r/arc.txt 2>&1; echo "== arc: exit $?"; grep -E '^(DartForge |FAIL|DART!)' /tmp/r/arc.txt; sh scripts/check-native-report.sh /tmp/r/arc.txt || bad=1
cp /tmp/r/* short-reports/; echo "PROBE-DONE bad=$bad"; exit $bad
