// The most specific extension of each access: a tie of the types they extend,
// instantiated for the receiver, is decided by the types at the bounds (JS18).
extension G<T> on T {
  String get name2 => 'G';
  String m2() => 'G.m';
  set s2(int v) => print('G.s');
  String operator +(Object? o) => 'G+';
  String operator [](Object? o) => 'G[]';
  void operator []=(Object? a, Object? b) => print('G[]=');
  String operator -() => 'G-';
  String call(int a) => 'G()';
}

extension O on Object {
  String get name2 => 'O';
  String m2() => 'O.m';
  set s2(int v) => print('O.s');
  String operator +(Object? o) => 'O+';
  String operator [](Object? o) => 'O[]';
  void operator []=(Object? a, Object? b) => print('O[]=');
  String operator -() => 'O-';
  String call(int a) => 'O()';
}

extension En on Enum {
  String get name2 => 'En';
  String m2() => 'En.m';
  set s2(int v) => print('En.s');
  String operator +(Object? o) => 'En+';
  String operator [](Object? o) => 'En[]';
  void operator []=(Object? a, Object? b) => print('En[]=');
  String operator -() => 'En-';
  String call(int a) => 'En()';
}

enum E { a }

// The type a value was wrapped in decides, not the one it has at run time.
extension type Wrapped(Enum e) {}

extension Wr on Wrapped {
  String get name2 => 'Wr';
  String m2() => 'Wr.m';
  set s2(int v) => print('Wr.s');
  String operator +(Object? o) => 'Wr+';
  String operator [](Object? o) => 'Wr[]';
  void operator []=(Object? a, Object? b) => print('Wr[]=');
  String operator -() => 'Wr-';
  String call(int a) => 'Wr()';
  int get rw => 1000;
  set rw(int v) => print('Wr set $v');
}

extension type Counted(List<int> l) {}

extension Co on Counted {
  int operator [](String k) => 7;
  void operator []=(String k, int v) => print('Co []= $v');
  int get length => 70;
}

// Read and written by a compound assignment.
extension RwObject on Object {
  int get rw => 1;
  set rw(int v) => print('RwObject set $v');
}

extension RwGeneric<T> on T {
  int get rw => 100;
  set rw(int v) => print('RwGeneric set $v');
}

extension RwNum on num {
  int get rw => 10;
  set rw(int v) => print('RwNum set $v');
}

extension IxList<T> on List<T> {
  String get last2 => 'IxList';
}

extension IxInts on List<int> {
  String get last2 => 'IxInts';
}

class Box {}

extension BoxGeneric<T> on T {
  int operator [](String k) => 1;
  void operator []=(String k, int v) => print('BoxGeneric []= $v');
}

extension BoxOnly on Box {
  int operator [](String k) => 5;
  void operator []=(String k, int v) => print('BoxOnly []= $v');
}

class A<T> {}

class B<T> extends A<T> {}

extension Xa<T> on A<T> {
  String get w => 'Xa<$T>';
}

extension Xn<T extends num> on A<T> {
  String get w => 'Xn<$T>';
}

extension Xi on A<int> {
  String get w => 'Xi';
}

extension Li<T> on Iterable<T> {
  String get k => 'Li<$T>';
  String get k2 => 'Li2';
}

extension Ll<T> on List<T> {
  String get k => 'Ll<$T>';
}

extension Lt<T, L extends List<T>> on L {
  String get k2 => 'Lt<$T,$L>';
}

extension Nn<T extends Object> on T {
  String get z => 'Nn<$T>';
}

extension Nq<T> on T? {
  String get z => 'Nq<$T>';
}

extension Fn<R> on R Function() {
  String get fz => 'Fn<$R>';
}

extension Ff on Function {
  String get fz => 'Ff';
}

extension Pr<T> on T {
  String pr() => 'Pr<$T>';
}

extension Pc<T extends Comparable<T>> on T {
  String pr() => 'Pc<$T>';
}

extension Ps on String {
  String pr() => 'Ps';
}

void f<T extends Enum>(T t) {
  print(t.name2);
  print(t.m2());
}

void main() {
  Enum e = E.a;
  Object o = 1;
  print(e.name2);
  print(e.m2());
  e.s2 = 1;
  print(e + 1);
  print(e[0]);
  e[0] = 1;
  print(-e);
  print(e(1));
  print(o.name2);
  print(o.m2());
  o.s2 = 1;
  print(o + 1);
  print(o[0]);
  o[0] = 1;
  print(-o);
  print(o(1));
  print(E.a.name2);
  print(E.a.m2());
  f(E.a);
  print((e..s2 = 2).m2());
  print(e.name2.length);
  print(e?.name2);
  e.s2 = e.name2.length;
  print(A<int>().w);
  print(A<num>().w);
  print(A<String>().w);
  print(B<int>().w);
  print(B<double>().w);
  print([1].k);
  print(<int>{1}.k);
  print([1].k2);
  print(<int>{}.k2);
  int? q = 1;
  print(q.z);
  print(1.z);
  q = int.tryParse('x');
  print(q.z);
  print((() => 1).fz);
  print(((int a) => 1).fz);
  print(1.pr());
  print('a'.pr());
  print([1].pr());
  print(DateTime(1).pr());
  final t = e.m2;
  print(t());
  num n = 3;
  print([1].last2);
  print(<num>[1].last2);
  print(<dynamic>[1].last2);
  1.rw += 2;
  E.a.rw++;
  Box()['k'] += 3;
  Box()['k'] = 4;
  print(Box()['k']);
  print(n.rw);
  n.rw ??= 1;
  Box b = Box();
  b['k'] ??= 1;
  print(b['k']++);
  final w = Wrapped(E.a);
  print(w.name2);
  print(w.m2());
  w.s2 = 1;
  print(w + 1);
  print(w[0]);
  w[0] = 1;
  print(-w);
  print(w(1));
  w.rw += 1;
  print(w.rw++);
  print((w..s2 = 2).m2());
  print(w.e.name2);
  e.rw += 1;
  final c = Counted([1, 2]);
  c['k'] += 3;
  c['k'] = 4;
  print(c['k']);
  print(c.length);
  print(c.l.length);
}
