// `value(…)` runs the `call` of an extension: the one written in `Ext(x)(…)`, or
// the one for the static type of the value, which may be an extension type, a
// type parameter below one, or a promoted variable.

extension type W(int i) {}

extension C on W {
  String call(int a) => 'C$i.$a';
  String m() => 'C.m';
  String get g => 'C.g';
  set s(int v) => print('C.s=$v');
  int get rw => 1;
  set rw(int v) => print('C.rw=$v');
  String operator +(int o) => 'C+$o';
  String operator [](int o) => 'C[$o]';
  void operator []=(int o, int v) => print('C[$o]=$v');
}

extension Ci on int {
  String Function(int) get pick => (a) => 'int.pick$a';
  String call(int a) => 'int$this.$a';
  String m() => 'int.m';
  String get g => 'int.g';
  set s(int v) => print('int.s=$v');
  int get rw => 100;
  set rw(int v) => print('int.rw=$v');
  String operator [](int o) => 'int[$o]';
  void operator []=(int o, int v) => print('int[$o]=$v');
}

extension Co on Object {
  String call(int a) => 'object$this.$a';
  String m() => 'object.m';
  String get g => 'object.g';
}

extension Ca on int {
  String Function(int) get pick => (a) => 'getter.pick$a';
  String Function(int) get call => (a) => 'getter$this.$a';
}

extension type S(int i) {
  String call(int a) => 'S$i.$a';
  String m() => 'S.m';
  String get g => 'S.g';
  int get rw => 5;
  set rw(int v) => print('S.rw=$v');
  String operator [](int o) => 'S[$o]';
}

extension type V(int j) implements W {}

String byBound<T extends W>(T t) {
  t.s = 1;
  t.rw += 2;
  t[3] = 4;
  return '${t(9)} ${t.call(9)} ${t.m()} ${t.g} ${t[1]} ${t + 1} ${C(t)(9)} ${C(t).m()}';
}

String byBoundS<T extends S>(T t) {
  t.rw += 2;
  return '${t(9)} ${t.call(9)} ${t.m()} ${t.g} ${t[1]}';
}

String twice<T extends W, U extends T>(U u) => '${u(1)} ${u.m()} ${u.g}';

String promoted<T>(T t) => t is W ? '${t(1)} ${t.m()} ${t.g}' : 'no';

class Holder<T extends W> {
  final T value;
  Holder(this.value);
  String run() => '${value(1)} ${value.m()} ${this.value.g} ${value[2]}';
}

extension type P<T>(List<T> l) {}

extension G<T> on P<T> {
  T Function(int) get call => (i) => l[i];
}

extension Cs on S {
  String call(int a) => 'no';
}

class Call {
  String call(int a) => 'Call.$a';
}

extension type K(Call c) implements Call {}

extension Ck on K {
  String call(int a) => 'no';
}

class O {
  W w = W(4);
  W get g => W(5);
  static W s = W(6);
}

W make() => W(7);

void main() {
  final w = W(1);
  print(C(w)(3));
  print(Co(8)(9));
  print(Ca(8)(9));
  print(Ci(8)(9));
  print('${Ca(8).pick(1)} ${Ci(8).pick(1)}');
  print(C(V(2))(9));
  print(byBound(w));
  print(byBound(V(3)));
  print(byBoundS(S(4)));
  print(twice<W, V>(V(5)));
  print(promoted<W>(W(6)));
  print(promoted<Object?>(W(6)));
  print(Holder(w).run());
  print(Holder<V>(V(7)).run());
  final f = w.call;
  print(f(5));
  print(P(<String>['a', 'b'])(1));
  print(P(<int>[3, 4])(1) + 1);
  print(S(3)(7));
  print(Cs(S(3))(7));
  final o = O();
  print('${o.w(8)} ${o.g(8)} ${O.s(8)} ${make()(8)} ${(w)(8)}');
  print(K(Call())(1));
  W? n = o.w(0).isEmpty ? null : w;
  print(n?.call(1));
  if (n != null) print(n(2));
  print(n!(3));
}
