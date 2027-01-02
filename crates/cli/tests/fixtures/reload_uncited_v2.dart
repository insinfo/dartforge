import 'dart:async';

int helper() => 42;

int count = 5;

class A {
  int field = 7;
  int method(int n) => n + inner();
  int inner() => 1;
  int get getter => field * 2;
  set setter(int v) => field = v;
  static int fixed = 30;
  static int of(A a) => a.field + fixed;
}

class B extends A {
  final int extra;
  B() : extra = helper();
  int method(int n) => extra + n;
}

abstract class Low {
  int low() => 3;
}

class High extends Low {
  int low() => 30;
  int Function() up() => () => 0;
}

extension Twice on int {
  int get doubled => this * 2;
}

final A kept = A();
final saved = <String, Function>{};
final gate = Completer<A>();
int waited = 0;

void main() {
  print('main');
  Timer.periodic(Duration(milliseconds: 25), (t) => tick());
}

String t(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return '${e.runtimeType}';
  }
}

class C extends A {
  int method(int n) => 1000 + n;
}

void tick() {
  if (!gate.isCompleted) {
    gate.complete(C());
    return;
  }
  final results = [
    for (final MapEntry(:key, :value) in saved.entries)
      '$key ${t(() => value is Function(A) ? value(C()) : value())}',
  ];
  print('v2 $waited $results');
}
