// The functions change their signatures in the second version, and closures of the first
// one go on calling them.
import 'dart:async';

final saved = <String, Function>{};

String t(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return e is TypeError ? 'TypeError' : '${e.runtimeType}';
  }
}

int result() => 1;
int parameter(int x) => x;
int wider(int x) => x;
num narrower() => 1;
int optional(int x) => x;
int fewer(int x, [int y = 5]) => x + y;
int more(int x) => x;
int named({int a = 1}) => a;
T generic<T>(T x) => x;
String text() => 'abc';
int called() => 1;
int get read => 1;
int order({int a = 0, int b = 0}) => a * 10 + b;

class C {
  static int of() => 1;
  int method() => 1;
  int call1() => method();
}

class D {
  final int x;
  D(int v) : x = v;
  D.optional() : x = 1;
  String toString() => 'D $x';
}

extension E on int {
  int ext() => 1;
}

void main() {
  print('main');
  saved['result'] = () => result();
  saved['result used'] = () => result() + 1;
  saved['parameter'] = () => parameter(3);
  saved['wider'] = () => wider(3);
  saved['narrower'] = () => narrower();
  saved['optional'] = () => optional(3);
  saved['fewer'] = () => fewer(3);
  saved['more'] = () => more(3);
  saved['named'] = () => named(a: 3);
  saved['constructor'] = () => D(3);
  saved['constructor optional'] = () => D.optional();
  saved['order'] = () => order(a: 1, b: 2);
  saved['generic'] = () => generic<int>(3);
  saved['text'] = () => text().length;
  saved['called'] = () => called();
  saved['read'] = () => read;
  saved['static'] = () => C.of();
  saved['method'] = () => C().method();
  saved['this'] = () => C().call1();
  saved['extension'] = () => 1.ext();
  saved['tear-off result'] = result;
  saved['tear-off static'] = C.of;
  Timer.periodic(Duration(milliseconds: 20), (t) => tick());
}

void tick() {
  print('v1 ${[
    for (final e in saved.entries) '${e.key} ${t(() => e.value())}'
  ].join(', ')}');
}
