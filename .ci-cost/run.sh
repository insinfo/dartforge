#!/usr/bin/env bash
# FE59, CLI6, N175 and N176: tests, and the size and the time of executables with and without them.
set -uo pipefail
export CARGO_TERM_COLOR=never DARTFORGE_CACHE_DIR=/tmp/cost-cache; bad=0; here=$PWD
git worktree add -q /tmp/base HEAD && (cd /tmp/base && git apply -R "$here/.ci-cost/fe66.diff" && git apply -R "$here/.ci-cost/fe64.diff" && git apply -R "$here/.ci-cost/n175.diff" && git apply -R "$here/.ci-cost/cli6.diff" && git apply -R "$here/.ci-cost/fe59.diff") || exit 2
for t in base new; do
  d=/tmp/base; [ $t = new ] && d=$here
  (cd $d && CARGO_TARGET_DIR=/tmp/target-$t cargo build --locked --release -p dartforge-cli -p dartforge-emit-js-production --features dartforge-cli/native,dartforge-cli/jit 2>&1 | grep -E '^error|Finished' -A8 | head -40)
  [ -x /tmp/target-$t/release/dartforge ] || exit 2
done
cat > /tmp/generic.dart <<'D'
class Box<E> {
  final List<E> l;
  Box(this.l);
  R fold<R>(R start, R f(R a, E e)) {
    var r = start;
    for (final e in l) r = f(r, e);
    return r;
  }
  E pick<R>(E f(R x), R y) => f(y);
}
void main(List<String> args) {
  final n = args.isEmpty ? 100 : int.parse(args[0]);
  final l = List<int>.generate(100, (i) => i);
  final Box<Object> any = Box<int>(l);
  final box = Box<int>(l);
  var s = 0;
  for (var i = 0; i < n; i++) {
    s += l.map((x) => x + i).fold<int>(0, (a, b) => a + b);
    s += box.fold<int>(0, (a, b) => a + b);
    s += l.where((x) => x.isEven).map<int>((x) => x * 2).length;
    s += any.pick<int>((x) => x, i) as int;
    s += box.pick<int>((x) => x, i);
  }
  print(s);
}
D
echo 'void main() => print("hello");' > /tmp/hello.dart
echo "== bytes: base new, plain and --optimize"
for p in /tmp/hello.dart /tmp/generic.dart bench/http/server.dart bench/performance/{collections,json,calls,strings}.dart $(ls corpus/native/*.dart | awk 'NR%60==0'); do
  o="$(basename $p)"
  for m in "" --optimize; do for c in base new; do f=/tmp/x-$c$m-$(basename $p .dart); /tmp/target-$c/release/dartforge aot $p $f $m > /tmp/log.txt 2>&1 || tail -3 /tmp/log.txt; o="$o $(stat -c %s $f 2>/dev/null)"; done; done; echo "$o"
done
echo "== the same output, and seconds of processor (least of 9, base then new)"
for p in generic collections calls; do for m in "" --optimize; do
  a=""; [ $p = generic ] && { a=200000; [ -z "$m" ] && a=20000; }
  o="$p $m"
  for c in base new; do best=999; for i in 1 2 3 4 5 6 7 8 9; do s=$( { TIMEFORMAT=%U; time timeout 60 /tmp/x-$c$m-$p $a > /tmp/out-$c.txt 2>/dev/null; } 2>&1 ); best=$(echo "$s $best" | awk '{print ($1<$2)?$1:$2}'); done; o="$o $best"; done
  echo "$o"
done; done
/tmp/x-base-generic 100; /tmp/x-new-generic 100
export CARGO_TARGET_DIR=/tmp/target-new
cargo test --locked --release --no-fail-fast -p dartforge-runtime --test ownership 2>&1 | grep -E "^test result|FAILED|panicked" -A3 | head -20
cargo test --locked --release --no-fail-fast -p dartforge-emit-native --lib 2>&1 | grep -E "^test result|FAILED|panicked|^error" -A3 | head -40
t() { echo "-- $*"; cargo test --locked --release --no-fail-fast "$@" > /tmp/test.txt 2>&1 || bad=1; grep -E '^test |panicked|^error|\.dart: ' -A3 /tmp/test.txt | grep -v '^--' | cut -c1-260 | head -60; }
t -p dartforge-elements -- file_of_uri file_addresses two_addresses part_of part_by
t -p dartforge-lsp --lib -- part_of
t -p dartforge-types --test bodies -- enum written_getters
t -p dartforge-emit-js --test changed_sdk --test rejection
t -p dartforge-emit-js-production --test library_by_two_addresses --test names_of_the_output -- --include-ignored
echo "== processor time of 20 compilations, development and production (s): base new base new"
for c in base new base new; do s=$( { TIMEFORMAT=%U; time for i in $(seq 20); do for p in corpus/js/53_enums_membros.dart bench/performance/collections.dart; do /tmp/target-$c/release/dartforge-jsprod $p -o /tmp/o.js > /dev/null 2>&1; /tmp/target-$c/release/dartforge compile-js $p -o /tmp/o > /dev/null 2>&1; done; done; } 2>&1 ); echo "$c $s"; done
exit $bad
