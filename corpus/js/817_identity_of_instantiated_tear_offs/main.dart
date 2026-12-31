// The instantiation of a static or top-level function is one constant wherever it is
// written, of a class, a mixin, an enum, an extension or an extension type; that of a
// variable, a getter, an instance or a type parameter is a new object each time.
import 'lib.dart';
import 'lib.dart' as p;

typedef F = int Function(int);

T top<T>(T x) => x;
T name<T>(T x) => x;
T constructor<T>(T x) => x;

class A {
  static T st<T>(T x) => x;
  static T name<T>(T x) => x;
  static T length<T>(T x) => x;
  static T prototype<T>(T x) => x;
  static T $x<T>(T x) => x;
  static T _private<T>(T x) => x;
  static const kept = st;
  static final last = st;
  static T Function<T>(T) get getter => st;
  T inst<T>(T x) => x;
  void self() {
    const F k = st;
    const F n = name;
    const F v = _private;
    print('class ${identical(st<int>, k)} ${identical(name<int>, n)} ${identical(_private<int>, v)}');
  }
}

class G<X> {
  G([this.x]);
  factory G.make() => G<X>();
  G.named();
  X? x;
  static T st<T>(T x) => x;
}

mixin M {
  static T st<T>(T x) => x;
  void self() {
    const F k = st;
    print('mixin ${identical(st<int>, k)}');
  }
}

class WithM with M {}

enum Color {
  red;

  static T st<T>(T x) => x;
}

extension Ext on String {
  static T st<T>(T x) => x;
  static T name<T>(T x) => x;
  static T _private<T>(T x) => x;
  static const kept = st;
  T inst<T>(T x) => x;
  void self() {
    const F k = st;
    const F v = _private;
    F f = st;
    print('extension ${identical(st<int>, k)} ${identical(_private<int>, v)} ${identical(f, k)}');
    print('its instance ${identical(inst<int>, inst<int>)} ${inst<int> == inst<int>}');
  }
}

extension Gen<X> on List<X> {
  static T st<T>(T x) => x;
}

extension type Id(int i) {
  static T st<T>(T x) => x;
  T inst<T>(T x) => x;
}

extension type Box<X>(X x) {
  static T st<T>(T x) => x;
}

typedef Alias = A;
typedef AliasG<X> = G<X>;

void show(String what, List<(Object, Object)> pairs) =>
    print('$what ${pairs.map((p) => '${identical(p.$1, p.$2)}/${p.$1 == p.$2}').join(' ')}');

F implicit(T Function<T>(T) f) => f;

void generic<S>() {
  show('type parameters', [
    (A.st<S>, A.st<S>), (Ext.st<S>, Ext.st<S>), (Id.st<S>, Id.st<S>), (top<List<S>>, top<List<S>>)]);
}

void main() {
  const F c1 = top, c2 = A.st, c3 = G.st, c4 = M.st, c5 = Color.st, c6 = Ext.st, c7 = Gen.st, c8 = Id.st, c9 = Box.st;
  show('explicit', [
    (top<int>, c1), (A.st<int>, c2), (G.st<int>, c3), (M.st<int>, c4), (Color.st<int>, c5),
    (Ext.st<int>, c6), (Gen.st<int>, c7), (Id.st<int>, c8), (Box.st<int>, c9)]);
  F i1 = top, i2 = A.st, i3 = G.st, i4 = M.st, i5 = Color.st, i6 = Ext.st, i7 = Gen.st, i8 = Id.st, i9 = Box.st;
  show('implicit', [
    (i1, c1), (i2, c2), (i3, c3), (i4, c4), (i5, c5), (i6, c6), (i7, c7), (i8, c8), (i9, c9)]);
  const F n1 = name, n2 = A.name, n3 = A.length, n4 = A.prototype, n5 = A.$x, n6 = Ext.name, n7 = constructor;
  show('names', [
    (name<int>, n1), (A.name<int>, n2), (A.length<int>, n3), (A.prototype<int>, n4), (A.$x<int>, n5),
    (Ext.name<int>, n6), (constructor<int>, n7)]);
  const F l1 = p.top, l2 = C.st, l3 = E.st, l4 = p.C.st, l5 = p.E.st;
  show('libraries', [
    (p.top<int>, l1), (C.st<int>, l2), (E.st<int>, l3), (p.C.st<int>, l4), (p.E.st<int>, l5), (p.E.st<int>, l3)]);
  const F a1 = Alias.st;
  show('alias', [(Alias.st<int>, a1), (Alias.st<int>, c2), (Alias.kept<int>, c2)]);
  const F k1 = hidden, k2 = C.kept, k3 = Ext.kept;
  const local = top;
  show('constants', [
    (hidden<int>, k1), (C.kept<int>, k2), (Ext.kept<int>, k3), (A.kept<int>, c2), (local<int>, c1),
    ((top)<int>, c1), ((Ext.st)<int>, c6)]);
  F q1 = (top), q2 = ((A.st)), q3 = a1 == c2 ? (top) : A.st, q4 = (hidden);
  G<int> Function() r1 = (G.new), r2 = G.new, r3 = (G.named), r4 = (AliasG.new), r5 = AliasG.new;
  show('parentheses', [
    (q1, c1), (q2, c2), (q3, c1), (q4, k1), ((((top)))<int>, c1), ((top)<int>, (top)<int>), ((hidden)<int>, k1)]);
  show('constructors in parentheses', [
    (r1, r2), (r3, G<int>.named), (r4, r5), (r1, r4), ((G.new)<int>, G<int>.new), ((AliasG.new)<int>, AliasG<int>.new)]);
  final variable = top;
  final a = A();
  show('variables', [
    (A.last<int>, c2), (A.last<int>, A.last<int>), (A.getter<int>, c2), (variable<int>, variable<int>),
    (implicit(top), implicit(top)), (a.inst<int>, a.inst<int>), (''.inst<int>, ''.inst<int>)]);
  show('other types', [
    (top<num>, c1), (Ext.st<num>, c6), (Ext.st<int>, Gen.st<int>), (Id.st<int>, Box.st<int>), (A.st<int>, G.st<int>)]);
  F conditional(bool b) => b ? Ext.st : Id.st;
  show('conditional', [(conditional(true), c6), (conditional(false), c8)]);
  show('constructors', [
    (G<int>.new, G<int>.new), (G<int>.named, G<int>.named), (G<int>.make, G<int>.make), (Box<int>.new, Box<int>.new),
    (Id.new, Id.new)]);
  generic<int>();
  a.self();
  WithM().self();
  ''.self();
}
