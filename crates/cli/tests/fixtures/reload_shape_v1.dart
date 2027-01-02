// Code of the first version makes objects of classes with more fields in the second one,
// and uses objects of its new classes.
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
  A() : a = 1;
  int foo() => 1;
}

class B extends A {}

class C extends B {
  int foo() => super.foo() + 100;
  String toString() => 'C $a';
}

class G<T> {
  T v;
  G(this.v);
  String toString() => 'G<$T> $v';
}

mixin M on A {
  int m = 5;
  int Function() viaSuper() => () => super.foo();
  int Function() viaField() => () => m;
  void Function(int) write() => (x) => m = x;
}

class D extends A with M {
  String toString() => 'D $m';
}

class E extends A {
  int foo() => 7;
}

void main() {
  print('main');
  saved['create'] = () => A();
  saved['create C'] = () => C();
  saved['create G'] = () => G<int>(3);
  saved['create with mixin'] = () => D();
  saved['tear-off C'] = C.new;
  saved['mixin super'] = (M o) => o.viaSuper()();
  saved['mixin field'] = (M o) => o.viaField()();
  saved['mixin write'] = (M o) {
    o.write()(50);
    return o.m;
  };
  saved['record'] = (Object o) => o is Record;
  saved['record text'] = (Record o) => '$o ${o == o}';
  saved['list'] = (List<int> o) => o.length;
  saved['iterable'] = (Iterable<int> o) => o.first;
  saved['compare'] = (Comparable<Object> o) => o.compareTo('');
  final d = D();
  saved['same mixin super'] = d.viaSuper();
  saved['same mixin field'] = d.viaField();
  Timer.periodic(Duration(milliseconds: 20), (t) => tick());
}

void tick() {
  print('v1 ${saved.length}');
}
