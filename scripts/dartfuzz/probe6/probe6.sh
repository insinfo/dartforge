#!/usr/bin/env bash
# probe6.sh: the tests named in tests.txt, `verify` of the new programs of corpus/js, then the short corpus.
set -uo pipefail
cd "$(dirname "$0")"; P=$PWD; cd ../../..; bad=0; rm -rf /tmp/r; mkdir -p /tmp/r
while read -r args; do [ -n "$args" ] || continue; echo "== cargo test $args"; cargo test --release $args 2>&1 | tail -120 | tee -a /tmp/r/tests.txt | cut -c1-400; [ "${PIPESTATUS[0]}" = 0 ] || bad=1; done < "$P/tests.txt"
[ -f "$P/extra.sh" ] && . "$P/extra.sh"
for n in $(git diff --name-only --diff-filter=d HEAD^ HEAD -- corpus/js | cut -d/ -f3 | cut -d_ -f1 | sort -u); do
  echo "== verify $n"; ./target/release/dartforge-differential verify --filter "$n" 2>&1 | tee -a /tmp/r/verify.txt || bad=1; done
! grep -E '^(ORACLE!|MARKER)' /tmp/r/verify.txt || bad=1
bash scripts/short-corpus.sh || bad=1; mkdir -p short-reports; cp /tmp/r/* short-reports/; echo "PROBE-DONE bad=$bad"; exit $bad
