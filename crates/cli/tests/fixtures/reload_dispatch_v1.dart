// Closures of the first version over the classes of the second one: a new subclass
// overrides every member, and a subclass loses its overrides.
import 'dart:async';

final saved = <String, Function>{};

String t(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return e is String ? 'threw $e' : '${e.runtimeType}';
  }
}

abstract class I {
  int work();
}

class A implements I {
  int field = 1;
  int work() => 1;
  int get getter => 1;
  set setter(int v) => field = v;
  int operator [](int i) => 1;
  int opt([int x = 1]) => x;
  int call() => 1;
  int viaThis() => work();
  A self() => this;
}

class B extends A {
  int work() => 10;
  int opt([int x = 10]) => x;
}

void main() {
  print('main');
  saved['method'] = (A a) => a.work();
  saved['interface'] = (I a) => a.work();
  saved['getter'] = (A a) => a.getter;
  saved['setter'] = (A a) => a.setter = 3;
  saved['read'] = (A a) => a.field;
  saved['write'] = (A a) => a.field = 4;
  saved['index'] = (A a) => a[0];
  saved['default'] = (A a) => a.opt();
  saved['call'] = (A a) => a();
  saved['this'] = (A a) => a.viaThis();
  saved['tear-off'] = (A a) => a.work;
  saved['chain'] = (A a) => a.self().work();
  saved['is'] = (Object a) => a is A;
  saved['as'] = (Object a) => (a as A).getter;
  saved['switch'] = (Object a) =>
      switch (a) { B() => 'B', A(:final getter) => 'A $getter', _ => 'none' };
  saved['dynamic'] = (dynamic a) => a.work();
  saved['cascade'] = (A a) => (a..setter = 6).field;
  saved['null'] = (A? a) => a?.work();
  Timer.periodic(Duration(milliseconds: 20), (t) => tick());
}

final b = B();

void tick() {
  print('v1 ${saved.length} ${b.work()}');
}
