#!/usr/bin/env bash
# changed-sdk-known.sh OUT KNOWN (proof only): OUT, of the test changed_sdk, says nothing that KNOWN does not
export LC_ALL=C
grep -E '^/.*\.dart: ' "$1" | sed -E 's#^.*/dart-sdk/lib/##' | sort -u > /tmp/found.txt
sort -u "$2" > /tmp/known-sorted.txt
grep -E '^test (the_changed|result)|^SKIPPED|panicked' "$1"
echo "found: $(wc -l < /tmp/found.txt), known: $(wc -l < /tmp/known-sorted.txt)"
echo "new:"; comm -23 /tmp/found.txt /tmp/known-sorted.txt
echo "gone:"; comm -13 /tmp/found.txt /tmp/known-sorted.txt
[ -z "$(comm -23 /tmp/found.txt /tmp/known-sorted.txt)" ] || { echo "WRONG: new diagnostics"; exit 1; }
grep -q '^test the_changed_files_of_the_sdk_have_no_new_diagnostic \.\.\. ok' "$1" && { echo "ok: the test passed"; exit 0; }
# It failed: the reason must be the list, as long as its panic says.
n=$(wc -l < /tmp/found.txt | tr -d ' ')
[ "$n" -gt 0 ] && grep -A1 'changed_sdk\.rs:[0-9:]*$' "$1" | grep -qx "$n:" && { echo "ok: only the known ones"; exit 0; }
echo "WRONG: the test failed for another reason"; tail -60 "$1"; exit 1
