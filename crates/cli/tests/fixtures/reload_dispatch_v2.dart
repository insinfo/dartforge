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

class B extends A {}

class C extends A {
  int work() => 20;
  int get getter => 20;
  set setter(int v) => super.setter = v * 10;
  int get field => super.field + 100;
  set field(int v) => super.field = v * 2;
  int operator [](int i) => 20;
  int opt([int x = 20]) => x;
  int call() => 20;
}

void main() {
  print('main');
  Timer.periodic(Duration(milliseconds: 20), (t) => tick());
}

final b = B();

void tick() {
  final out = [];
  for (final e in saved.entries) {
    final c = C();
    String run(Object o) => t(() {
          final f = e.value;
          final r = f(o);
          return r is Function ? r() : r;
        });
    out.add('${e.key} ${run(c)}/${c.field} ${run(b)}');
  }
  print('v2 $out');
}
