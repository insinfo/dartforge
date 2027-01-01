#!/usr/bin/env bash
# probe6.sh: the tests named in tests.txt, `verify` of the new programs of corpus/js, then the short corpus.
set -uo pipefail
cd "$(dirname "$0")"; P=$PWD; cd ../../..; bad=0; rm -rf /tmp/r; mkdir -p /tmp/r
while read -r args; do [ -n "$args" ] || continue; echo "== cargo test $args"; cargo test --release $args 2>&1 | tail -120 | tee -a /tmp/r/tests.txt | cut -c1-400; [ "${PIPESTATUS[0]}" = 0 ] || bad=1; done < "$P/tests.txt"
# The files of the SDK that sdk_patches changes, with the types of 3.6.2 and of 3.14.5 (the web job of the CI runs it with 3.6.2).
# With 3.14.5 only the web half: dartforge_wasm names a file that 3.14.5 does not have. CONTROL: with a mistake of types put in, it must fail.
if ! git diff --quiet HEAD^ HEAD -- crates/emit_js/src/sdk_patches.rs; then
  curl -sSfL -o /tmp/d14.zip https://storage.googleapis.com/dart-archive/channels/stable/release/3.14.5/sdk/dartsdk-linux-x64-release.zip && mkdir -p /tmp/d14 && unzip -q /tmp/d14.zip -d /tmp/d14 || bad=1
  T=crates/emit_js/tests/changed_sdk.rs; sed 's/for target in \["dartforge_native", "dartforge_wasm"\]/for target in [""; 0]/' $T > crates/emit_js/tests/changed_sdk_web.rs; cmp -s $T crates/emit_js/tests/changed_sdk_web.rs && bad=1
  sdk() { echo "== $1, library $(cat "$2/../version")"; DARTFORGE_SDK_LIB=$2 cargo test --release -p dartforge-emit-js --test $1 > /tmp/r/one-sdk.txt 2>&1; c=$?; cat /tmp/r/one-sdk.txt >> /tmp/r/changed_sdk.txt; grep -E "^test |\.dart: |^error|panicked" /tmp/r/one-sdk.txt | cut -c1-300; return $c; }
  N=/tmp/d14/dart-sdk/lib; sdk changed_sdk "$DARTFORGE_SDK_LIB" || bad=1; sdk changed_sdk_web "$DARTFORGE_SDK_LIB" || bad=1; sdk changed_sdk_web $N || bad=1
  cp crates/emit_js/src/sdk_patches.rs /tmp/keep.rs; sed -i "s/final tear = JS<Object>('!', /final tear = JS('', /" crates/emit_js/src/sdk_patches.rs; cmp -s /tmp/keep.rs crates/emit_js/src/sdk_patches.rs && bad=1
  echo "== CONTROL, must fail"; cp /tmp/r/changed_sdk.txt /tmp/keep.txt; sdk changed_sdk_web $N && { echo "the control passed"; bad=1; }; mv /tmp/keep.txt /tmp/r/changed_sdk.txt; cp /tmp/keep.rs crates/emit_js/src/sdk_patches.rs; rm crates/emit_js/tests/changed_sdk_web.rs
fi
[ -f "$P/extra.sh" ] && . "$P/extra.sh"
for n in $(git diff --name-only --diff-filter=d HEAD^ HEAD -- corpus/js | cut -d/ -f3 | cut -d_ -f1 | sort -u); do
  echo "== verify $n"; ./target/release/dartforge-differential verify --filter "$n" > /tmp/r/one.txt 2>&1; c=$?; cat /tmp/r/one.txt | tee -a /tmp/r/verify.txt
  # As in proof.yml, a program that only runs on the web (DART!) is not a failure; any other one is.
  [ "$c" = 0 ] || { grep -q '^DART!' /tmp/r/one.txt && ! grep -E '^(FAIL|DARTFAIL|DDC!)' /tmp/r/one.txt; } || bad=1; done
! grep -E '^(ORACLE!|MARKER)' /tmp/r/verify.txt || bad=1
bash scripts/short-corpus.sh || bad=1; mkdir -p short-reports; cp /tmp/r/* short-reports/; grep -hE 'FAILED|panicked' /tmp/r/tests.txt /tmp/r/changed_sdk.txt 2>/dev/null | sed 's/^/TEST: /' | cut -c1-300; echo "PROBE-DONE bad=$bad"; exit $bad
