#!/usr/bin/env bash
# Proof only: the executables and the JavaScript of programs with loops, by the
# compiler of this commit (twice, to see what varies by itself) and by the one
# of its parent.
set -uo pipefail
cd "$(dirname "$0")/.."
list=$(ls bench/performance/*.dart bench/comparison/{color_numeric,color_numeric_performance,collection_operations,string_buffer,json_encode,utf8_convert,gc_frame,nullable_equality}.dart corpus/native/856_*.dart corpus/js/930_*.dart; grep -lE 'for \((var|int|final int) [a-z]+ = 0; [a-z]+ < [A-Za-z_.]+\.length; ' corpus/js/*.dart corpus/native/*.dart)
list=$(echo "$list" | sort -u)
echo "programs: $(echo "$list" | wc -l)"
one() {
  f=$1; to=$2; n=$(basename "$f" .dart); w=/tmp/same/$n; mkdir -p "$w"
  for o in plain optimize; do
    flag=; [ $o = optimize ] && flag=--optimize
    rm -f "$w/a"; target/release/dartforge aot "$f" "$w/a" --sdk /opt/dart-sdk/lib $flag > "$w/log" 2>&1 && mv "$w/a" "$to/$n.$o.exe" || head -3 "$w/log" > "$to/$n.$o.failed"
  done
  for l in 1 2 3 4; do for s in 0 1; do
    rm -f "$w/a.js"; DARTFORGE_JSPROD_SSA=$s target/release/dartforge-jsprod "$f" -o "$w/a.js" -O$l --own-sdk --sdk /opt/dart-sdk/lib > "$w/log" 2>&1 && mv "$w/a.js" "$to/$n.O$l.ssa$s.js" || head -3 "$w/log" > "$to/$n.O$l.ssa$s.failed"
  done; done
}
export -f one
all() { mkdir -p "/tmp/$1"; export DARTFORGE_NATIVE_CACHE=/tmp/cache-$1 DARTFORGE_CACHE_DIR=/tmp/cachejs-$1; echo "$list" | xargs -P 4 -I{} bash -c "one {} /tmp/$1"; echo "$1: $(ls /tmp/$1/*.exe | wc -l) executables, $(ls /tmp/$1/*.js | wc -l) scripts, $(ls /tmp/$1/*.failed 2>/dev/null | wc -l) not compiled"; }
all new; all again
changed=$(git diff --name-only HEAD^ HEAD -- crates)
git checkout --quiet HEAD^ -- $changed
cargo build --locked --release -p dartforge-cli -p dartforge-differential -p dartforge-jit -p dartforge-emit-js-production --features dartforge-cli/native,dartforge-cli/jit,dartforge-differential/embedded-llvm || exit 1
all old
git checkout --quiet HEAD -- $changed
mkdir -p same-code
for pair in "new again" "old new"; do
  set -- $pair; same=0; echo "== $1 and $2"
  for f in $(ls /tmp/$1 /tmp/$2 | grep -E '\.(exe|js|failed)$' | sort -u); do
    if cmp -s "/tmp/$1/$f" "/tmp/$2/$f"; then same=$((same+1)); continue; fi
    echo "DIFFERS $f $(stat -c %s /tmp/$1/$f 2>/dev/null) $(stat -c %s /tmp/$2/$f 2>/dev/null)"
    [ "$1" = old ] && cp "/tmp/old/$f" "same-code/old-$f" && cp "/tmp/new/$f" "same-code/new-$f"
  done
  echo "the same: $same"
done
for f in same-code/old-*.js; do [ -e "$f" ] && { echo "--- $f"; diff "$f" "same-code/new-${f#same-code/old-}" | cut -c1-300 | head -60; }; done
# What changed in each executable, by function, without the addresses.
fns() { llvm-objdump-22 -d --no-show-raw-insn --no-leading-addr "$1" 2>/dev/null | sed -E 's/0x[0-9a-f]+/H/g; s/^[0-9a-f]+ //; s/\b[0-9a-f]{5,}\b/H/g' | awk '/^<.*>:$/{n=$0;next}{print n"\t"$0}' ; }
PATH=/usr/lib/llvm-22/bin:$PATH
command -v llvm-objdump-22 > /dev/null || fns() { llvm-objdump -d --no-show-raw-insn --no-leading-addr "$1" | sed -E 's/0x[0-9a-f]+/H/g; s/\b[0-9a-f]{5,}\b/H/g' | awk '/^<.*>:$/{n=$0;next}{print n"\t"$0}'; }
for f in same-code/old-*.exe; do
  [ -e "$f" ] || continue
  g=same-code/new-${f#same-code/old-}; fns "$f" > /tmp/o.txt; fns "$g" > /tmp/n.txt
  echo "--- $f: functions that differ"; diff /tmp/o.txt /tmp/n.txt | grep '^[<>]' | sed -E 's/^([<>]) (<[^\t]*)\t.*/\1 \2/' | sort | uniq -c | sort -rn | head -12
done
exit 0
