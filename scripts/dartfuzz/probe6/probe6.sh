#!/usr/bin/env bash
# probe6.sh: the tests named in tests.txt, `verify` of the new programs of corpus/js, then the short corpus.
set -uo pipefail
cd "$(dirname "$0")"; P=$PWD; cd ../../..; bad=0; rm -rf /tmp/r; mkdir -p /tmp/r
while read -r args; do [ -n "$args" ] || continue; echo "== cargo test $args"; cargo test --release $args 2>&1 | tail -120 | tee -a /tmp/r/tests.txt | cut -c1-400; [ "${PIPESTATUS[0]}" = 0 ] || bad=1; done < "$P/tests.txt"
[ -f "$P/extra.sh" ] && . "$P/extra.sh"
for n in $(git diff --name-only --diff-filter=d HEAD^ HEAD -- corpus/js | cut -d/ -f3 | cut -d_ -f1 | sort -u); do
  echo "== verify $n"; ./target/release/dartforge-differential verify --filter "$n" > /tmp/r/one.txt 2>&1; c=$?; cat /tmp/r/one.txt | tee -a /tmp/r/verify.txt
  # As in proof.yml, a program that only runs on the web (DART!) is not a failure; any other one is.
  [ "$c" = 0 ] || { grep -q '^DART!' /tmp/r/one.txt && ! grep -E '^(FAIL|DARTFAIL|DDC!)' /tmp/r/one.txt; } || bad=1; done
! grep -E '^(ORACLE!|MARKER)' /tmp/r/verify.txt || bad=1
bash scripts/short-corpus.sh || bad=1; mkdir -p short-reports; cp /tmp/r/* short-reports/; grep -hE 'FAILED|panicked' /tmp/r/tests.txt | sed 's/^/TEST: /' | cut -c1-300; echo "PROBE-DONE bad=$bad"; exit $bad
