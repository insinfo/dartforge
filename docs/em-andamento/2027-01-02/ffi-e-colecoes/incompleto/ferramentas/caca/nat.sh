# nat.sh SHA NAME...: AOT (plain and --optimize) and JIT answers of ours, in o/NAME.{aot,opt,run}
B=../../tmp-main/bin/$1/dartforge; shift; L=/Volumes/DISK/tools/dart/3.6.2/dart-sdk
export DARTFORGE_SDK_LIB=$L/lib DARTFORGE_DART_SDK=$L DARTFORGE_LLVM_DIR=/Volumes/DISK/llvm/LLVM-22.1.8-macOS-ARM64 DARTFORGE_HEAP_MAX_MB=512
lim() { perl -e 'alarm 200; exec @ARGV' "$@"; }
for n in "$@"; do for m in aot opt; do f=; [ $m = opt ] && f=--optimize; rm -f o/$n.exe; lim $B aot t/$n.dart o/$n.exe $f --sdk $L/lib > o/$n.log 2>&1 && { lim o/$n.exe > o/$n.$m 2>&1; echo "$n $m exit $?"; } || { echo "$n $m refused"; head -c 400 o/$n.log; }; rm -f o/$n.exe; done
lim $B run t/$n.dart --sdk $L/lib > o/$n.run 2>&1; echo "$n run exit $?"; done
