# nat2.sh SHA NAME...: AOT, AOT --optimize and JIT of ours against the VM 3.6.2, with the time of each build
B=../../tmp-main/bin/$1/dartforge; shift; L=/Volumes/DISK/tools/dart/3.6.2/dart-sdk; cd "$(dirname "$0")"
export DARTFORGE_SDK_LIB=$L/lib DARTFORGE_DART_SDK=$L DARTFORGE_LLVM_DIR=/Volumes/DISK/llvm/LLVM-22.1.8-macOS-ARM64 DARTFORGE_HEAP_MAX_MB=512
lim() { perl -e 'alarm 1500; exec @ARGV' "$@"; }
for n in "$@"; do for m in aot opt run; do T0=$SECONDS; rm -f o/$n.$m; if [ $m = run ]; then lim $B run t/$n.dart --sdk $L/lib > o/$n.run 2> o/$n.err; c=$?; else f=; [ $m = opt ] && f=--optimize; lim $B aot t/$n.dart o/$n.$m.exe $f --sdk $L/lib > o/$n.log 2>&1 || { echo "$n $m not compiled after $((SECONDS-T0)) s: $(grep -v Warning o/$n.log | tail -1 | cut -c1-200)"; continue; }; lim o/$n.$m.exe > o/$n.$m 2> o/$n.err; c=$?; rm -f o/$n.$m.exe; fi
echo "$n $m exit $c, $((SECONDS-T0)) s, lines $(wc -l < o/$n.$m) of $(wc -l < o/$n.vm), different $(diff o/$n.vm o/$n.$m | grep -c '^<')"; diff o/$n.vm o/$n.$m | head -6 | cut -c1-240; done; done
