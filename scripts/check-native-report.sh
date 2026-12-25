#!/bin/sh
# Fails when a report of dartforge-differential has a failure that
# corpus/known-native-failures.txt does not list, a program of that list that
# passes, a difference between the JIT and the executable, or no scoreboard.
# usage: scripts/check-native-report.sh REPORT
set -eu
report=$1
known=$(dirname "$0")/../corpus/known-native-failures.txt
bad=0
grep -q '^DartForge ' "$report" || { echo "$report: no scoreboard"; exit 1; }
for name in $(awk '$1 == "FAIL" { print $2 }' "$report"); do
  if awk -v n="$name" '$1 == n { found = 1 } END { exit !found }' "$known"; then
    echo "known failure: $name"
  else
    echo "NEW FAILURE: $name"
    bad=1
  fi
done
for name in $(awk '$1 == "ok" { print $2 }' "$report"); do
  if awk -v n="$name" '$1 == n { found = 1 } END { exit !found }' "$known"; then
    echo "KNOWN FAILURE THAT PASSES: $name (remove its line from corpus/known-native-failures.txt)"
    bad=1
  fi
done
if grep '^JIT × AOT:' "$report" | grep -vq ', 0 divergent'; then
  echo "the JIT and the executable differ"
  bad=1
fi
exit $bad
