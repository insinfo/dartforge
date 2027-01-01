# changed_sdk.rs with the libraries of 3.6.2 and of 3.14.5, and two controls that must fail; nothing else of the short round.
curl -sSfL -o /tmp/d14.zip https://storage.googleapis.com/dart-archive/channels/stable/release/3.14.5/sdk/dartsdk-linux-x64-release.zip && mkdir -p /tmp/d14 && unzip -q /tmp/d14.zip -d /tmp/d14 || bad=1
T=crates/emit_js/tests/changed_sdk.rs; N=/tmp/d14/dart-sdk/lib; J=native_sdk/libraries.json
sdk() { echo "== $1, library $(cat "$2/../version")"; s=$SECONDS; DARTFORGE_SDK_LIB=$2 cargo test --release -p dartforge-emit-js --test changed_sdk > /tmp/r/one-sdk.txt 2>&1; c=$?; (echo "== $1"; cat /tmp/r/one-sdk.txt) >> /tmp/r/changed_sdk.txt; grep -E "^test |SKIPPED|\.dart: |^error|panicked|not seen|does not exist" /tmp/r/one-sdk.txt | cut -c1-400; echo "== exit $c in $((SECONDS - s)) s"; return $c; }
sdk "the test" "$DARTFORGE_SDK_LIB" || bad=1; sdk "the test" $N || bad=1
grep -q SKIPPED /tmp/r/one-sdk.txt || { echo "TEST: no SKIPPED line with 3.14.5"; bad=1; }
cp $J /tmp/keep.json; sed -i 's#_internal/wasm/lib/io_patch.dart#_internal/wasm/lib/io_patch_2.dart#' $J; cmp -s $J /tmp/keep.json && bad=1
sdk "CONTROL 1, a wrong name with an SDK that has the file, must fail" "$DARTFORGE_SDK_LIB" && { echo "TEST: control 1 passed"; bad=1; }
sdk "CONTROL 2, a wrong name with an SDK that does not have the file, must fail" $N && { echo "TEST: control 2 passed"; bad=1; }
cp /tmp/keep.json $J; cp $T /tmp/keep.rs; sed -i 's/find("(.!., ").unwrap();/find("<").unwrap();/' $T; cmp -s $T /tmp/keep.rs && bad=1
sdk "CONTROL 3, no mistake put in, must fail" $N && { echo "TEST: control 3 passed"; bad=1; }
cp /tmp/keep.rs $T; mkdir -p short-reports; cp /tmp/r/* short-reports/; echo "PROBE-DONE bad=$bad"; exit $bad
