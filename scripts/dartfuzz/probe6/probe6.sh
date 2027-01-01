#!/usr/bin/env bash
# probe6.sh: the tests named in tests.txt, `verify` of the new programs of corpus/js, then the short corpus.
set -uo pipefail
cd "$(dirname "$0")"; P=$PWD; cd ../../..; bad=0; rm -rf /tmp/r; mkdir -p /tmp/r
# Without a program the short corpus proves nothing: say so at once, not as a failure at the end.
[ -s .short-programs ] || git diff --name-only --diff-filter=d HEAD^ HEAD -- corpus/js corpus/native | grep -q . || { echo "TEST: nenhum programa pedido: the diffs change no program of the corpus and PROGRAMS of mkprobe7.sh names none"; exit 2; }
while read -r args; do [ -n "$args" ] || continue; echo "== cargo test $args"; cargo test --release $args > /tmp/r/one-test.txt 2>&1 || bad=1; cat /tmp/r/one-test.txt >> /tmp/r/tests.txt; sed -n '/^failures:/,$p' /tmp/r/one-test.txt | cut -c1-400 | head -80; grep -E '^test result|FAILED|^error' /tmp/r/one-test.txt | cut -c1-300; done < "$P/tests.txt"
# The files of the SDK that a diff changes, with the types of 3.6.2 and of 3.14.5: the test has its own control. With 3.14.5 main has the
# lines of known.txt; a diff may not add one.
if ! git diff --quiet HEAD^ HEAD -- crates/emit_js/src/sdk_patches.rs crates/emit_js/src/sdk_patches native_sdk; then
  curl -sSfL -o /tmp/d14.zip https://storage.googleapis.com/dart-archive/channels/stable/release/3.14.5/sdk/dartsdk-linux-x64-release.zip && mkdir -p /tmp/d14 && unzip -q /tmp/d14.zip -d /tmp/d14 || bad=1
  sdk() { echo "== changed_sdk, library $(cat "$1/../version")"; DARTFORGE_SDK_LIB=$1 cargo test --release -p dartforge-emit-js --test changed_sdk > /tmp/r/one-sdk.txt 2>&1; c=$?; cat /tmp/r/one-sdk.txt >> /tmp/r/changed_sdk.txt; grep -E "^test |SKIPPED|^error|not seen" /tmp/r/one-sdk.txt | cut -c1-300; return $c; }
  sdk "$DARTFORGE_SDK_LIB" || { echo "TEST: changed_sdk fails with 3.6.2"; bad=1; }
  sdk /tmp/d14/dart-sdk/lib; c=$?; grep -E '^/.*\.dart: ' /tmp/r/one-sdk.txt | sed -E 's#^.*/dart-sdk/lib/##' | LC_ALL=C sort -u > /tmp/r/found-3145.txt; grep -v '^#' "$P/known.txt" > /tmp/known.txt
  new=$(LC_ALL=C comm -13 /tmp/known.txt /tmp/r/found-3145.txt); [ -z "$new" ] || { echo "TEST: new with 3.14.5: $new"; bad=1; }
  # A failure without a list is another one: a file that does not load, the control, a compilation error.
  [ $c = 0 ] || [ -s /tmp/r/found-3145.txt ] && ! grep -qE "not seen|^error(\[|: could not)" /tmp/r/one-sdk.txt || { echo "TEST: changed_sdk fails with 3.14.5 for another reason"; bad=1; }
fi
[ -f "$P/extra.sh" ] && . "$P/extra.sh"
for n in $(git diff --name-only --diff-filter=d HEAD^ HEAD -- corpus/js | cut -d/ -f3 | cut -d_ -f1 | sort -u); do
  echo "== verify $n"; ./target/release/dartforge-differential verify --filter "$n" > /tmp/r/one.txt 2>&1; c=$?; cat /tmp/r/one.txt | tee -a /tmp/r/verify.txt
  # As in proof.yml, a program that only runs on the web (DART!) is not a failure; any other one is.
  [ "$c" = 0 ] || { grep -q '^DART!' /tmp/r/one.txt && ! grep -E '^(FAIL|DARTFAIL|DDC!)' /tmp/r/one.txt; } || bad=1; done
! grep -E '^(ORACLE!|MARKER)' /tmp/r/verify.txt || bad=1
bash scripts/short-corpus.sh || bad=1; mkdir -p short-reports; cp /tmp/r/* short-reports/; grep -hE 'FAILED|panicked' /tmp/r/tests.txt /tmp/r/changed_sdk.txt 2>/dev/null | sed 's/^/TEST: /' | cut -c1-300; echo "PROBE-DONE bad=$bad"; exit $bad
