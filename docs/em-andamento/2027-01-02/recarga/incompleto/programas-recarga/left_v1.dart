import "dart:async";

class B {
  int a = 1;
  String f() => "B.f";
  String g() => "B.g";
  String get h => "B.h";
  String toString() => "B";
}

class P extends B {
  int b = 2;
  String g() => "P.g";
  String both() => "both ${f()} $a $b";
}

class D extends P {
  int c = 3;
  String own() => "own $a $b $c ${f()} ${g()} $h";
  String g() => "D.g ${super.g()}";
}

class E extends D {
  int d = 4;
  String own() => "E ${super.own()} $d";
}

abstract class Q {
  String f() => "Q.f";
}

class R extends Q {}

class M1 extends P {
  noSuchMethod(Invocation i) => "nsm";
}

final live = <Object>[D(), E(), P(), R(), M1()];

final old = <String, Object? Function()>{
  "own": () => (live[0] as D).own(),
  "own E": () => (live[1] as D).own(),
  "new D": () => D().own(),
  "new E": () => E().own(),
  "c": () => (live[0] as D).c++,
  "a": () => (live[1] as D).a++,
};

void main() => Timer.periodic(const Duration(milliseconds: 100), (_) => tick());

void tick() => print("v1 ${run()}");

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
