#!/usr/bin/env bash
# Only on this branch: the programs of the official suite that differ, with the corrections in the change, by the
# runner of the suite, next to `dart compile exe` and dart2js; small programs about texts; and the memory of a first compilation.
set -uo pipefail
cd "$(dirname "$0")/.."
rm -rf ./short-reports; mkdir -p short-reports
FORGE=$PWD/target/release/dartforge
{
  cat > /tmp/hello.dart <<<'void main() { print("hello"); }'
  for i in first second; do
    DARTFORGE_CACHE_DIR=/tmp/cold /usr/bin/time -v "$FORGE" aot /tmp/hello.dart /tmp/hello --optimize 2> /tmp/time.txt; echo "hello, $i: exit $?"; grep -E "Maximum resident|Elapsed" /tmp/time.txt
  done
} > short-reports/memory.txt 2>&1
git clone -q --depth 1 --branch 3.6.2 --filter=blob:none --sparse https://github.com/dart-lang/sdk.git /tmp/dart || exit 2
git -C /tmp/dart sparse-checkout set tests/language pkg/expect pkg/async_helper || exit 2
python3 scripts/run-language-suite.py setup --checkout /tmp/dart --tag 3.6.2 | tail -3
{
  for c in cold2 cold; do
    DARTFORGE_CACHE_DIR=/tmp/$c /usr/bin/time -v "$FORGE" aot target/language-suite/sdk/tests/language/abstract/object_method_test.dart /tmp/omt --optimize --packages target/language-suite/sdk/.dart_tool/package_config.json 2> /tmp/time.txt; echo "object_method_test, cache $c: exit $?"; grep -E "Maximum resident|Elapsed" /tmp/time.txt
  done
} >> short-reports/memory.txt 2>&1
cat short-reports/memory.txt
export DARTFORGE_HEAP_MAX_MB=256 DARTFORGE_CACHE_DIR=$PWD/target/language-suite/forge-cache
sort -u .short-suite-js .short-suite-native > all.txt
bad=0
suite() { # <name> <arguments>...: complete, whatever differs
  local name=$1; shift
  python3 scripts/run-language-suite.py "$@" --out "$name" --jobs 4 --timeout 60 --memory-limit 6 | tail -2 | cut -c1-300
  grep -q '"state": "complete"' "target/language-suite/results/$name.run.json" || { echo "NOT COMPLETE: $name"; bad=1; }
}
suite vm vm --list all.txt
suite dartaot dartaot --list .short-suite-native
for level in O2 O4; do
  suite dart2js dart2js --js-level "-$level" --list .short-suite-js
  cp target/language-suite/results/dart2js.json "short-reports/dart2js-$level.json"
  suite "js-$level" jsprod --js-level "-$level" --list .short-suite-js
  python3 scripts/run-language-suite.py report "js-$level" > "short-reports/js-$level.txt"
  rm -f target/language-suite/results/dart2js.*
done
suite native native --list .short-suite-native
suite native-symbolic native --stack-trace symbolic --list .short-suite-native
for n in native native-symbolic; do python3 scripts/run-language-suite.py report $n > short-reports/$n.txt; done
cp target/language-suite/results/{vm,dartaot,js-O2,js-O4,native,native-symbolic}.json short-reports/
mkdir -p min; cd min
cat > texts.dart <<'D'
import 'dart:async';
noargs() {}
class A { int get g => 1; void m(int a) {} }
void t(String what, void Function() f) { try { f(); print('$what: nothing'); } catch (e) { print('$what: ${e.runtimeType}: $e'); } }
void main() {
  dynamic n; dynamic a = A(); dynamic s = 'x'; dynamic f = noargs; dynamic c = () {}; dynamic g = <T>(T x) => x;
  t('if null', () { if (n) {} });
  t('not null', () { print(!n); });
  t('or', () { print(n || true); });
  t('while', () { while (n) {} });
  t('null as bool', () { bool b = n; print(b); });
  t('string as bool', () { if (s) {} });
  t('null call', () => n());
  t('null method', () => n.foo(1));
  t('function', () => f('bar'));
  t('closure', () => c('bar'));
  t('closure, named', () => c(x: 1));
  t('closure, type argument', () => c<int>());
  t('function, type argument', () => f<int>());
  t('generic, two type arguments', () => g<int, int>(1));
  t('method', () => a.m());
  t('getter called', () => a.g(1));
  t('no method', () => a.zz(1, b: 2));
  t('string method', () => s.zz(1));
  t('list too long', () => List.filled(0x7FFFFFFFFFFFFFFF, null));
}
D
cat > mirrors.dart <<'D'
import 'dart:mirrors';
class A { int m(int a) => a; }
void t(String what, Object? Function() f) { try { print('$what: ${f()}'); } catch (e) { print('$what: ${e.runtimeType}'); } }
void main() {
  final a = reflect(A());
  t('method', () => a.invoke(#m, [1]).reflectee);
  t('missing', () => a.invoke(#zz, [1]));
  t('arguments', () => a.invoke(#m, []));
  final s = reflect('string');
  t('string', () => s.invoke(#substring, [1]).reflectee);
  t('string, missing', () => s.invoke(#zz, [1]));
  t('string, private', () => s.invoke(MirrorSystem.getSymbol('_setAt', s.type.owner as LibraryMirror), [0, 65]));
}
D
for p in texts mirrors; do
  dart run $p.dart > $p.vm 2>&1; { dart compile exe $p.dart -o $p.exe && ./$p.exe; } > $p.aot 2>&1
  for m in none symbolic; do { "$FORGE" aot $p.dart $p.$m.bin --optimize --stack-trace $m && ./$p.$m.bin; } > $p.$m 2>&1; done
done
cp ./*.vm ./*.aot ./*.none ./*.symbolic ../short-reports/; cd ..
for f in js-O2 js-O4 native native-symbolic; do echo "##### $f"; grep -E '^(==|tests)' "short-reports/$f.txt" | cut -c1-200; done
exit $bad
