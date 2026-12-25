// The default of a `super.x` without one of its own is that of the superclass
// constructor, through any number of classes, but only when its static type is a
// subtype of the parameter's: otherwise it is `null`.
class W {
  final Object? o;
  W([this.o = 'txt']);
  W.named({this.o = 1});
  W.wide([Object? value = 3]) : o = value;
  const W.list([this.o = const <int>[1]]);
}

class X extends W {
  X([int? super.o]);
  X.named({int? super.o}) : super.named();
  X.same({num? super.o}) : super.named();
  X.wide([int? super.value]) : super.wide();
  const X.list([List<num>? super.o]) : super.list();
  const X.strings([List<String>? super.o]) : super.list();
}

// The chain copies `null`, not the text.
class Y extends X {
  Y([super.o]);
  Y.named({super.o = 5}) : super.named();
}

class Z extends W {
  Z([super.o]);
}

class A {
  final int a;
  final String? s;
  const A([this.a = 1, this.s = 'd']);
  const A.named({this.a = 7, this.s});
}

class B extends A {
  const B([super.a, super.s]);
  const B.named({super.a, super.s = 'b'}) : super.named();
}

class G<T> {
  final T? value;
  final List<T> items;
  const G([this.value, this.items = const []]);
}

class H extends G<int> {
  const H([super.value, super.items]);
}

mixin M {
  String describe() => 'M';
}

class E = A with M;
class P<T> = G<List<T>> with M;

mixin N {}

class E2 = E with N;
class P2 = P<int> with N;

// The defaults and the types cross a mixin application.
class F extends E {
  final int z;
  const F([super.a, super.s]) : z = 2;
  const F.named({super.a})
      : z = 3,
        super.named();
}

class Q extends P<String> {
  const Q([super.value, super.items]);
}

// And a chain of them.
class F2 extends E2 {
  const F2([super.a, super.s]);
  const F2.named({super.a, super.s}) : super.named();
}

class Q2 extends P2 {
  Q2([super.value, super.items]);
}

class R {
  final int v;
  R._([this.v = 5]);
  factory R([int v]) = S;
}

class S extends R {
  S([super.v = 6]) : super._();
}

class T extends R {
  T([super.v]) : super._();
}

Object? called(Function f) => f();

void main() {
  print([X().o, X(4).o, X.named().o, X.same().o, X.wide().o]);
  print([const X.list().o, const X.strings().o, X.strings().o]);
  print([Y().o, Y(1).o, Y.named().o, Z().o, Z(null).o]);
  print([B().a, B().s, B(3).s, B.named().a, B.named().s, B.named(a: 2).a]);
  print(identical(const B(), const B(1, 'd')));
  print(identical(const X.strings(), const X.strings(null)));
  print([
    H().value,
    H().items,
    const H().items,
    H(1, [2]).items
  ]);
  const f = F();
  print([f.a, f.s, f.z, f.describe(), F().a, F(9).a, const F(9, 'x').s]);
  print([const F.named().a, F.named(a: 4).a, identical(const F(1), f)]);
  print([
    Q().value,
    Q().items,
    Q(['a'], [[]]).items,
    const Q().describe()
  ]);
  print([const F2().a, F2().s, F2(3).s, F2.named().a, const F2.named(a: 4).a]);
  print([
    Q2().value,
    Q2().items,
    Q2([
      1
    ], [
      [2]
    ]).items
  ]);
  print([R().v, S().v, T().v]);
  // Through a tear-off.
  print([(called(X.new) as X).o, (called(Z.new) as Z).o]);
  print([(called(F.new) as F).a, (called(H.new) as H).items]);
}
