import 'dart:async';

const half = 2.5;
typedef F = String;

class B {
  const B();
}

class A {
  const A();
}

extension type const Id(String it) {}

class C {
  final Object x;
  const C(String this.x);
}

String f(int x) => '$x';

class K {
  final Object? a;
  const K(this.a);
  String toString() => 'K($a)';
}

/// The body that waits at the first `yield` goes on reading the constants of its text.
Iterable<Object> forms() sync* {
  yield const K(half + 1.0);
  yield const K(half + 1.0);
  yield const K(1 is F);
  yield const K(F);
  yield const K(const A() is B);
  yield const K(1 is Id);
  yield const K(Id);
  yield const [if (1 is F) 'yes' else 'no'];
  yield const K(f is int Function(int));
  yield const K(C.new is C Function(int));
}

final waiting = forms().iterator;
List<Object>? rest;

void main() {
  waiting.moveNext();
  print('main');
  Timer.periodic(Duration(milliseconds: 25), (t) => tick());
}

void tick() {
  final old = rest ??= [for (; waiting.moveNext();) waiting.current];
  print('v2 ${[...forms()]} $old');
}
