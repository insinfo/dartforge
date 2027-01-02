#!/bin/bash
# natbuild.sh OUT PROGRAM.dart...: exports the macos-x64 bundle with the x86_64 compiler (Rosetta), adds
# shim/compat1011.o to its runtimes and cross compiles each program (production) with the arm64 compiler;
# records what the Dart VM 3.6.2 prints. Run through heavy.sh.
W=$(cd "$(dirname "$0")/.." && pwd); OUT=$1; shift
export DARTFORGE_SDK_LIB=$DISK/tools/dart/3.6.2/dart-sdk/lib DARTFORGE_LLVM_DIR=$DISK/llvm/LLVM-22.1.8-macOS-ARM64
export DARTFORGE_NATIVE_CACHE=$W/native-cache MACOSX_DEPLOYMENT_TARGET=10.12
B=$W/bundle-x64
if [ ! -e "$B/target.json" ] || [ "$W/bin/x86_64-apple-darwin/dartforge" -nt "$B/target.json" ]; then
  rm -rf "$B"; "$W/bin/x86_64-apple-darwin/dartforge" export-target "$B" || exit 1
  for a in "$B"/runtime/*.a; do /usr/bin/ar -r "$a" "$W/shim/compat1011.o" || exit 1; done
fi
rm -rf "$OUT"; mkdir -p "$OUT/bin" "$OUT/want"; : > "$OUT/build-failed.txt"
for f in "$@"; do
  k=$(basename "${f%.dart}"); [ -d "$f" ] && f=$f/main.dart
  if nice "$W/bin/aarch64-apple-darwin/dartforge" aot "$f" "$OUT/bin/$k" --optimize --target macos-x64 --target-bundle "$B" > "$OUT/log" 2>&1; then
    "$W/watch.sh" 60 $DISK/tools/dart/3.6.2/dart-sdk/bin/dart "$f" > "$OUT/want/$k" 2> /dev/null < /dev/null; echo "exit $?" >> "$OUT/want/$k"
  else echo "$k: $(grep -v '^note' "$OUT/log" | tail -1 | cut -c1-200)" >> "$OUT/build-failed.txt"; fi
done
ls "$OUT/bin" | wc -l; cat "$OUT/build-failed.txt"
