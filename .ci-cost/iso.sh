#!/usr/bin/env bash
# tests/lib/isolate and tests/lib/async of the SDK 3.6.2, one compiler per container.
# base: the parent commit; mid: this one without .ci-cost/after.diff; new: this one.
set -uo pipefail
i=${CIRCLE_NODE_INDEX:-0}; names=(base mid new); t=${names[$i]}; s=2
case $t in
  base) git checkout --quiet HEAD^ -- crates native_sdk ;;
  mid) git apply -R .ci-cost/after.diff ;;
esac || exit 1
git status --short | wc -l
cargo build --locked --release -p dartforge-cli --features dartforge-cli/native || exit 1
sha256sum target/release/dartforge
git clone -q --depth 1 --branch 3.6.2 --filter=blob:none --sparse https://github.com/dart-lang/sdk.git /tmp/dart
git -C /tmp/dart sparse-checkout set tests/lib tests/language pkg/expect pkg/async_helper
export DARTFORGE_LANG_WORK=/tmp/lang; S="python3 scripts/run-language-suite.py"; L="--jobs 3 --timeout 60 --list .ci-cost/iso.txt"
$S setup --checkout /tmp/dart --tag 3.6.2 --suites lib 2>&1 | tail -1
# Compilations at the same time with a cold cache do not fit in the memory: warm it, one by one.
cat > /tmp/warm.dart <<'D'
import 'dart:async';
import 'dart:io';
import 'dart:isolate';
void main() async { final p = ReceivePort(); await Isolate.spawn(print, 'warm'); p.close(); Timer.run(() => stdout.writeln('warm')); }
D
time $PWD/target/release/dartforge aot /tmp/warm.dart /tmp/warm --optimize && /tmp/warm
# The child prints after its last message, and the program ends when the main isolate does.
T=/tmp/lang/sdk/tests/lib/isolate/typed_message_test.dart; ls -d /tmp/lang/*; [ -f $T ] || T=$(find /tmp/lang -name typed_message_test.dart | head -1)
$PWD/target/release/dartforge aot $T /tmp/typed --optimize --packages $(find /tmp/lang -maxdepth 4 -path '*.dart_tool/package_config.json' | head -1) && for k in $(seq 200); do timeout 20 /tmp/typed | md5sum; done | sort | uniq -c
$S vm $L --out isovm 2>&1 | tail -4
FORGE=$PWD/target/release/dartforge $S native $L --ref isovm --out iso-$t 2>&1 | tail -4
$S report iso-$t --ref isovm 2>&1 | cut -c1-300 | tail -60
mkdir -p /tmp/out; cp /tmp/lang/results/isovm.json /tmp/out/vm-$s.json; cp /tmp/lang/results/iso-$t.json /tmp/out/$t-$s.json && echo "ISO-DONE $t $s"
