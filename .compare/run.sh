#!/bin/bash
# run.sh slow|memory: main against the change, on one machine. A report, not a test: it never fails.
R=$PWD; C=$R/.compare; O=$RUNNER_TEMP/out; mkdir -p "$O"
main=$RUNNER_TEMP/main; stack=$RUNNER_TEMP/stack
build() { ( [ -d target ] && cp -r target "$1/"; cd "$1" && cargo build --locked --release -p dartforge-cli --features native,jit,dartforge-differential/embedded-llvm 2>&1 | tail -2 ); }
git worktree add -q --detach "$main" HEAD^ && build "$main"
git worktree add -q --detach "$stack" HEAD^ && ( cd "$stack" && git apply --index "$C/stack.patch" && git status --short | wc -l ) && build "$stack"
compile() { # tree lives program output
  ( cd "$1"; [ "$2" = default ] || export DARTFORGE_LONG_LIVES=$2
    export DARTFORGE_NATIVE_CACHE="$RUNNER_TEMP/cache-$(basename "$1")-$2"
    "${@:5}" ./target/release/dartforge compile-native --optimize "$3" -o "$4" ); }
source_of() { ls "$stack"/corpus/native/"$1"_*.dart | head -1; }
variants() { echo "$main default"; echo "$stack default"; echo "$stack 2"; echo "$stack 0"; }
if [ "$1" = slow ]; then
  export DARTFORGE_MEMORY=arc DARTFORGE_ARC_CHECK=1
  while read -r t l; do for p in 97 99 375 60 91 92 96 136 534; do
    compile "$t" $l "$(source_of $p)" "$O/$p-$(basename "$t")-$l" > /dev/null 2> "$O/log" || echo "COMPILE $p $(basename "$t") $l $(tail -1 "$O/log" | cut -c1-200)"; done; done < <(variants)
  one() { # binary stress turn
    [ "$2" = 1 ] && export DARTFORGE_GC_STRESS=1; s=$(date +%s%3N); timeout 450 "$1" > "$1.out$2$3" 2> "$1.err$2$3"; c=$?
    echo "RUN $(basename "$1") stress=$2 turn=$3 code=$c ms=$(($(date +%s%3N) - s)) lines=$(wc -l < "$1.out$2$3") sha=$(sha256sum < "$1.out$2$3" | cut -c1-8) last=$(tail -1 "$1.out$2$3" | cut -c1-60)"; }
  export -f one
  B=$(for p in 534 97 99 375 60 91 92 96 136; do while read -r t l; do echo "$O/$p-$(basename "$t")-$l"; done < <(variants); done)
  for b in $B; do [ -x "$b" ] && one "$b" 0 1; done
  # Where the time goes, twenty seconds of each, before the long runs.
  (sudo apt-get install -y -qq linux-tools-common "linux-tools-$(uname -r)" && sudo sysctl -q kernel.perf_event_paranoid=-1) > /dev/null 2>&1
  for p in 97 375; do for v in main-default stack-2; do
    DARTFORGE_GC_STRESS=1 timeout 20 perf record -q -F 199 -g -o "$O/perf" "$O/$p-$v" > /dev/null 2>&1
    echo "PROFILE $p $v"; perf report -i "$O/perf" --no-children --stdio -g none 2>/dev/null | grep -v '^#' | grep . | head -14 | cut -c1-150; done; done
  for b in $B; do [ -x "$b" ] && echo "$b"; done | xargs -P 3 -I{} bash -c 'one {} 1 1'
  for k in 2 3 4 5; do for b in $(echo "$B" | grep '/534-'); do one "$b" 1 $k; done; done
else
  export DARTFORGE_EXCEPTIONS=tables
  mem() { compile "$1" "$2" "$3" "$O/x$5" python3 -I "$C/mem.py" "$4" "$(basename "$1")-$2-$(basename "$3" .dart)"; }
  echo 'void main() => print(1);' > "$O/h.dart"
  while read -r t l; do mem "$t" $l "$O/h.dart" 13 0; for p in 953 955 375; do mem "$t" $l "$(source_of $p)" 13 0; done; done < <(variants)
  for l in 0 2; do for f in "$stack"/corpus/native/*.dart; do case $f in *953_*) ;; *) echo "$f";; esac; done |
    { k=0; while read -r f; do k=$((k + 1)); mem "$stack" $l "$f" 7 $((k % 2)) & [ $((k % 2)) = 0 ] && wait; done; wait; }; done
fi
echo COMPARE-DONE
exit 0
