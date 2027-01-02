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
  int Function() up() => () => super.low();
}

extension Twice on int {
  int get doubled => this * 2;
}

final A kept = A();
final saved = <String, Function>{};
final gate = Completer<A>();
int waited = 0;

Future<void> waiting() async {
  final a = await gate.future;
  waited = a.method(count) + count.doubled + helper();
}

void main() {
  print('main');
  waiting();
  saved['tear-off'] = helper;
  saved['method'] = (A a) => a.method(10);
  saved['getter'] = () => kept.getter + count++;
  saved['setter'] = () => kept.setter = 9;
  saved['static'] = A.of;
  saved['constructor'] = () => B().method(1);
  saved['extension'] = () => 4.doubled;
  saved['super'] = High().up();
  Timer.periodic(Duration(milliseconds: 25), (t) => tick());
}

String t(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return '${e.runtimeType}';
  }
}

void tick() {
  print('v1 ${saved.length}');
}
