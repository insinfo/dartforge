// ddc-wrong: dartdevc 3.6.2 stops at load with a JavaScript TypeError when a constructor has the name of a getter or of a setter that is alone in a superclass (it assigns the constructor over the accessor); the VM and dart2js -O2 are right.
// A named constructor and a static of a superclass may have the same name: they
// are properties of the same JavaScript function chain. The static may have only
// a setter or only a getter in use, be written with another name in JavaScript
// (`name`, `prototype`, a final `_`), be two classes above, or be private to
// another library.
import 'lib.dart';

class S {
  const S();
  static set x(Object a) => print('S.x= $a');
  static String get name => 'S';
  static int length = 3;
  static void foo() => print('S.foo');
  static final prototype = 'p';
  static int caller() => 1;
  static const arguments = 2;
  static set end_(Object a) => print('S.end_= $a');
  static int call = 4;
  static int apply = 5;
}

class C extends S {
  final int v;
  C.x(this.v);
  C.name(this.v);
  C.length(this.v);
  C.foo(this.v);
  C.prototype(this.v);
  C.caller(this.v);
  C.arguments(this.v);
  C.end_(this.v);
  C.call(this.v);
  C.apply(this.v);
  @override
  String toString() => '${kind(this)}($v)';
}

class D extends C {
  D.x(super.v) : super.x();
  D.name(super.v) : super.name();
  D.end_(int v) : this.x(v + 1);
}

class E extends S {
  factory E.x() => E._();
  factory E.name() = E._;
  E._();
  static int foo = 7;
}

mixin M {
  static set y(int v) => print('M.y= $v');
}

class F extends S with M {
  F.x();
  F.name();
  F.foo();
}

class Far extends F {
  Far.x() : super.x();
  Far.name() : super.name();
  Far.end_() : super.foo();
}

class Alias = C with M;

class Below extends Alias with M {
  Below.x(super.v) : super.name();
  Below.other(super.v) : super.x();
}

class G<T> {
  static int count = 0;
  static set made(int v) => count += v;
  static int get twice => count * 2;
}

class H<T> extends G<T> {
  final T value;
  H.count(this.value);
  H.made(this.value);
  H.twice(this.value);
  bool holds<Y>() => T == Y;
}

class I<T> extends H<List<T>> with M {
  I.made(super.value) : super.made();
  I.count(super.value) : super.count();
}

// Only one half of the pair is used, or none.
class OnlySetter {
  static int get a => 1;
  static set a(int v) => print('OnlySetter.a= $v');
  static int b = 1;
  static set never(int v) => print('never');
  static int get unused => 1;
}

class J extends OnlySetter {
  J.a();
  J.b();
  J.never();
  J.unused();
}

class OnlyGetter {
  static int get a => 1;
  static set a(int v) => print('OnlyGetter.a= $v');
}

class K extends OnlyGetter {
  K.a();
}

class P extends Middle {
  final int v;
  P._x(this.v);
  P._y(this.v);
  P._z(this.v);
}

class Q extends S {
  static int x = 8;
}

class R extends S {
  static int get x => 9;
}

class X extends S {
  static int x() => 10;
}

class U extends S {
  const U.x();
  const U.name();
  U.length();
}

enum V { a, b }

class Super {
  Super.values();
  Super.a();
}

class W extends Super {
  static int values = 11;
  static int get a => 12;
  W.values2() : super.values();
  W.b() : super.a();
}

/// The class of [o]: the text of a `Type` is another one in production.
String kind(Object o) => switch (o) {
      Below() => 'Below',
      Alias() => 'Alias',
      D() => 'D',
      C() => 'C',
      E() => 'E',
      Far() => 'Far',
      F() => 'F',
      J() => 'J',
      K() => 'K',
      U() => 'U',
      W() => 'W',
      _ => 'other'
    };

void main() {
  print([
    C.x(1),
    C.name(2),
    C.length(3),
    C.foo(4),
    C.prototype(5),
    C.caller(6),
    C.arguments(7),
    C.end_(8),
    C.call(9),
    C.apply(10)
  ]);
  S.x = 1;
  S.end_ = 2;
  S.length = 4;
  S.call++;
  S.apply++;
  S.foo();
  print([
    S.name,
    S.length,
    S.prototype,
    S.caller(),
    S.arguments,
    S.call,
    S.apply
  ]);
  print([D.x(8), D.name(9), D.end_(10)]);
  print([kind(E.x()), kind(E.name()), E.foo]);
  print([kind(F.x()), kind(F.name()), kind(F.foo())]);
  print([kind(Far.x()), kind(Far.name()), kind(Far.end_())]);
  M.y = 1;
  print([Alias.x(1), Alias.name(2), Alias.end_(3), Below.x(4), Below.other(5)]);
  print([
    H.count(1).holds<int>(),
    H<num>.made(2).value,
    H.twice('t').value,
    I.made(['a']).value,
    I<int>.count([1]).holds<List<int>>()
  ]);
  G.made = 5;
  print([G.count, G.twice]);
  print([kind(J.a()), kind(J.b()), kind(J.never()), kind(J.unused())]);
  OnlySetter.a = 6;
  print([kind(K.a()), OnlyGetter.a]);
  print([P._x(1).v, P._y(2).v, P._z(3).v]);
  Base.useAll();
  print(Base.take());
  Q.x = 12;
  print([Q.x, R.x, X.x()]);
  print([
    identical(const U.x(), const U.x()),
    identical(const U.name(), const U.x()),
    kind(U.length()),
    V.values.length
  ]);
  print([W.values, W.a, kind(W.values2()), kind(W.b())]);
  final tearOffs = [
    C.x,
    C.name,
    C.length,
    C.end_,
    Alias.prototype,
    Below.x,
    D.x
  ];
  print(tearOffs.map((f) => f(1)).toList());
  print(C.x == C.x);
  dynamic made = C.name;
  print(made(3));
}
