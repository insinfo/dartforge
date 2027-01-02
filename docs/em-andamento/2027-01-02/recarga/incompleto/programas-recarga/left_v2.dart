import "dart:async";

class B {
  int a = 1;
  String f() => "B.f";
  String g() => "B.g";
  String get h => "B.h2";
  String toString() => "B2";
}

class P extends B {
  int b = 2;
  String f() => "P.f2";
  String g() => "P.g2";
  String added() => "P.added ${f()}";
  bool operator ==(Object o) => false;
  int get hashCode => 1;
  String both() => "both ${f()} $a $b";
}

abstract class Q {
  String f() => "Q.f2";
  String added() => "Q.added";
}

final live = <Object>[];

final old = <String, Object? Function()>{};

void main() => Timer.periodic(const Duration(milliseconds: 100), (_) => tick());

void tick() => print("v2 ${run()}");

List<Object?> run() => [
  for (final e in old.entries) "${e.key}=${attempt(e.value)}",
  for (final o in live) ask(o),
];

String ask(Object o) {
  final dynamic d = o;
  return [
    attempt(() => o),
    attempt(() => d.f()),
    attempt(() => d.g()),
    attempt(() => d.h),
    attempt(() => d.both()),
    attempt(() => d.added()),
    attempt(() => d == d),
  ].join("/");
}

Object? attempt(Object? Function() f) {
  try {
    return f();
  } catch (e) {
    return e.runtimeType;
  }
}
