import "dart:async";

class B {
  int a = 1;
  String f() => "B.f2";
}

mixin M on B {
  int m = 10;
  String f() => "M.f2 ${super.f()} $m";
  String g() => "M.g2";
  String added() => "M.added";
}

mixin I {
  int i = 20;
  String h() => "I.h2 $i";
  String addedI() => "I.added";
  int? extra;
}

class P extends B with I {}

mixin I2 on Enum {
  String h() => "I2.h2 $name";
  String added() => "I2.added";
}

final live = <Object>[];

void main() => Timer.periodic(const Duration(milliseconds: 100), (_) => tick());

void tick() => print("v2 ${[for (final o in live) ask(o)]}");

String ask(Object o) {
  final dynamic d = o;
  return [
    attempt(() => d.f()),
    attempt(() => d.g()),
    attempt(() => d.h()),
    attempt(() => d.own()),
    attempt(() => d.added()),
    attempt(() => d.addedI()),
    attempt(() => d.i),
    attempt(() => d.extra),
  ].join("/");
}

Object? attempt(Object? Function() f) {
  try {
    return f();
  } catch (e) {
    return e.runtimeType;
  }
}
