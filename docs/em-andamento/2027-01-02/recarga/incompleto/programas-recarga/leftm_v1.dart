import "dart:async";

class B {
  int a = 1;
  String f() => "B.f";
}

mixin M on B {
  int m = 10;
  String f() => "M.f ${super.f()} $m";
  String g() => "M.g";
}

mixin I {
  int i = 20;
  String h() => "I.h $i";
}

class P extends B with I {}

class D extends P with M {
  int c = 3;
  String own() => "D $a $i $m $c ${f()} ${g()} ${h()}";
}

enum Color with I2 { red }

mixin I2 on Enum {
  String h() => "I2.h $name";
}

final live = <Object>[D(), Color.red, P()];

void main() => Timer.periodic(const Duration(milliseconds: 100), (_) => tick());

void tick() => print("v1 ${[for (final o in live) ask(o)]}");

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
