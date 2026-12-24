// Membros de extensão sobre extension types: o nome igual ao de um membro da
// representação (lista, String, int, enum, mapa) continua sendo o da extensão.
import 'dart:typed_data';
enum E { a, b }
extension type T(List<int> l) {}
extension X on T {
  int get length => 5;
  int operator [](int i) => 100 + i;
  void operator []=(int i, int v) => print('set $i $v');
  bool get isEmpty => true;
  bool get isNotEmpty => false;
  int get first => -1;
  int get last => -2;
  void add(int v) => print('add $v');
  bool contains(Object? o) => false;
  int removeLast() => -3;
  void clear() => print('clear');
}
extension type W(E e) {}
extension Y on W { int get index => 42; String get name => 'ext'; }
extension type S(String s) {}
extension Z on S { int get length => 7; String operator [](int i) => 'z$i'; int codeUnitAt(int i) => -i; bool get isEmpty => true; String substring(int a, [int? b]) => 'sub'; String operator +(Object o) => 'plus$o'; bool startsWith(Object p) => false; }
extension type I(int i) {}
extension Q on I { int operator +(int o) => -100; bool operator <(int o) => true; int operator -() => 77; int abs() => 9; int toInt() => 8; double toDouble() => 1.5; bool get isEven => false; int get hashCode2 => 1; int compareTo(int o) => 55; int operator ~() => 4; int operator >>(int o) => 6; }
extension type D(double d) {}
extension Dq on D { double operator *(double o) => 0.5; int floor() => -7; bool get isNaN => true; double sqrt2() => 1; double abs() => 3; int toInt() => 12; }
extension type U(Uint8List l) {}
extension Uq on U { int get length => 3; int operator [](int i) => 1000 + i; void operator []=(int i, int v) => print('U $i=$v'); }
extension type M(Map<String, int> m) {}
extension Mq on M { int? operator [](String k) => 11; void operator []=(String k, int v) => print('M $k=$v'); int get length => 9; bool containsKey(Object? k) => false; }
extension type F(int Function(int) f) {}
extension Fq on F { int call(int a) => -a; }
int sum(T t) { var s = 0; for (var i = 0; i < t.length; i++) { s += t[i]; } return s; }
int sumU(U t) { var s = 0; for (var i = 0; i < t.length; i++) { s += t[i]; } return s; }
int gen<A extends T>(A t) { var s = 0; for (var i = 0; i < t.length; i++) { s += t[i]; } t[0] = 2; t.add(4); return s + t.first; }
void main() {
  final t = T([1, 2]);
  print([t.length, t[0], t.isEmpty, t.isNotEmpty, t.first, t.last, t.contains(1), t.removeLast()]);
  t[0] = 9; t.add(3); t.clear(); t[1]++; t[1] += 4;
  print(t.l);
  print(sum(t)); print(sumU(U(Uint8List(2)))); print(gen(t));
  final w = W(E.b); print([w.index, w.name, w.e.index, w.e.name]);
  final s = S('abcd'); print([s.length, s[0], s.codeUnitAt(2), s.isEmpty, s.substring(1), s + 'x', s.startsWith('a')]);
  final i = I(3); print([i + 1, i < 1, -i, i.abs(), i.toInt(), i.toDouble(), i.isEven, i.compareTo(3), ~i, i >> 1]);
  final d = D(2.5); print([d * 3.0, d.floor(), d.isNaN, d.abs(), d.toInt()]);
  final u = U(Uint8List(2)); u[0] = 3; print([u.length, u[0], u.l]);
  final m = M({'a': 1}); m['b'] = 2; print([m['a'], m.length, m.containsKey('a'), m.m]);
  final f = F((x) => x * 2); print([f(3), f.f(3), f.call(3)]);
  var ii = I(3); 
  print(ii < 2 ? 'lt' : 'ge');
}
