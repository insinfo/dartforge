import 'dart:async';

class A {
  int x = 7;
  int y = 70;
  int f() => 1;
  int g() => 10;
}

class C implements A {
  String pad = 's';
  int y = 90;
  int x = 9;
  int f() => 2;
  int g() => 20;
}

final A kept = A();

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

void tick() {
  final a = kept;
  print('v3 ${[t(() => a.x), t(() => a.f()), t(() => a.g()), t(() => a.y)]}');
}
