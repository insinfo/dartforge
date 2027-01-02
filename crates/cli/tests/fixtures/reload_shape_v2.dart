import 'dart:async';

final saved = <String, Function>{};

String t(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return e is String ? 'threw $e' : '${e.runtimeType}';
  }
}

class A {
  final int a;
  int? a2;
  String? a3;
  A()
      : a = 1,
        a2 = 22,
        a3 = 'three';
  int foo() => 1;
}

class B extends A {
  int foo() => 2;
}

class C extends B {
  int foo() => super.foo() + 100;
  String toString() => 'C $a $a2 $a3';
}

class G<T> {
  T v;
  List<T>? w;
  G(this.v) : w = [v];
  String toString() => 'G<$T> $v $w';
}

mixin M on A {
  int m = 6;
  int? n = 8;
  int Function() viaSuper() => () => super.foo();
  int Function() viaField() => () => m;
  void Function(int) write() => (x) => m = x;
}

class D extends A with M {
  String toString() => 'D $m $n $a3';
}

class E extends A {
  int foo() => 7;
}

class F extends E with M {
  int? f1 = 1;
}

class L extends Iterable<int> implements Comparable<Object> {
  get iterator => [9].iterator;
  int compareTo(Object o) => 9;
}

void main() {
  print('main');
  Timer.periodic(Duration(milliseconds: 20), (t) => tick());
}

void tick() {
  final out = [];
  for (final e in saved.entries) {
    final f = e.value;
    out.add(
        '${e.key} ${t(() => e.key.startsWith('same') ? f() : f is Object? Function(M) ? '${f(F())} ${f(D())}' : f is Object? Function(Comparable<Object>) ? f(L()) : f is Object? Function(Iterable<int>) ? f(L()) : f is Object? Function(List<int>) ? f([
                1,
                2
              ]) : f is Object? Function(Record) ? f((1, x: 2)) : f())}');
  }
  print('v2 $out');
}
