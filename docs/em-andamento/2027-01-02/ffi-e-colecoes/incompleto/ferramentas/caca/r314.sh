# r314.sh SHA FILE...: native (aot and run) with the library of Dart 3.14.5
B=../../tmp-main/bin/$1/dartforge; shift; L=/Volumes/DISK/tools/dart/3.14.5/dart-sdk; cd "$(dirname "$0")"
export DARTFORGE_SDK_LIB=$L/lib DARTFORGE_DART_SDK=$L DARTFORGE_LLVM_DIR=/Volumes/DISK/llvm/LLVM-22.1.8-macOS-ARM64 DARTFORGE_HEAP_MAX_MB=512
lim() { perl -e 'alarm 250; exec @ARGV' "$@"; }
for f in "$@"; do n=$(basename $f .dart); lim $L/bin/dart $f > o/$n.vm314 2>&1; lim $B aot $f o/$n.exe --sdk $L/lib > o/$n.log 2>&1 && { lim o/$n.exe > o/$n.aot314 2> o/$n.err; echo "$n aot exit $?, different $(diff o/$n.vm314 o/$n.aot314 | grep -c '^[<>]')"; rm -f o/$n.exe; } || { echo "$n aot refused"; grep -v Warning o/$n.log | head -5 | cut -c1-400; }
lim $B run $f --sdk $L/lib > o/$n.run314 2> o/$n.err; echo "$n run exit $?, different $(diff o/$n.vm314 o/$n.run314 | grep -c '^[<>]')"; head -3 o/$n.err | cut -c1-400; done
