#!/bin/bash
# macaot.sh OUT MODE PROGRAM.dart...: dartforge aot on the MacBook itself (MODE prod or dev), with mac-toolchain/ over the
# MacPorts llvm-22; runs each program. Output and exit code in OUT/got, compile failures in OUT/failed.txt.
export DARTFORGE_HEAP_MAX_MB=${DARTFORGE_HEAP_MAX_MB:-256}
cd ~/dfwork/aot || exit 1; export LC_ALL=en_US.UTF-8
export DARTFORGE_SDK_LIB=$HOME/dfwork/js/sdk/lib DARTFORGE_NATIVE_SDK=$PWD/native_sdk DARTFORGE_LIB=$PWD/runtime
export DARTFORGE_LLVM_DIR=$PWD/toolchain DARTFORGE_NATIVE_CACHE=$PWD/cache MACOSX_DEPLOYMENT_TARGET=10.12
OUT=$1 MODE=$2; shift 2; O=; [ $MODE = prod ] && O=--optimize
rm -rf "$OUT"; mkdir -p "$OUT/bin" "$OUT/got"; : > "$OUT/failed.txt"; : > "$OUT/times.txt"
for f in "$@"; do k=$(basename "${f%.dart}"); [ -d "$f" ] && f=$f/main.dart; s=$(date +%s)
  if ! nice ../js/bin/dartforge aot "$f" "$OUT/bin/$k" $O > "$OUT/log" 2>&1; then cp "$OUT/log" "$OUT/$k.log"; echo "$k: $(grep -v '^note' "$OUT/log" | tail -1 | cut -c1-200)" >> "$OUT/failed.txt"; continue; fi
  m=$(date +%s); ./watch.sh 300 "$OUT/bin/$k" > "$OUT/got/$k" 2> "$OUT/err" < /dev/null; r=$?; [ $r -gt 128 ] && head -3 "$OUT/err" >> "$OUT/got/$k"
  echo "exit $r" >> "$OUT/got/$k"; echo "$k compile $((m - s)) s run $(($(date +%s) - m)) s" >> "$OUT/times.txt"
done
echo "$(ls "$OUT/got" | wc -l | tr -d ' ') ran, $(wc -l < "$OUT/failed.txt" | tr -d ' ') not compiled"; cat "$OUT/failed.txt"
