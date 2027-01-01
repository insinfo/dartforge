// prod-follows-dart2js: the class of a list is `JSArray` in its text.
// Compound assignments whose read and write are members of an extension or
// extension type, inherited or not: each receiver and index once, with the
// arguments of the declaring type.
class Box { int v = 1; List<int> l = [1, 2, 3]; }
int n = 0; Box bx() { n++; return b; } final b = Box(); int ix() { n += 10; return 1; }
extension R on Box { int get p { print('get p'); return v; } int operator [](int i) { print('[] $i'); return l[i]; } set p(int x) { print('set p $x'); v = x; } void operator []=(int i, int x) { print('[]= $i $x'); l[i] = x; } }
extension N<Q> on List<Q> { Type get q => Q; set q(Type t) => print('set q $Q $t'); int? get opt => null; set opt(int? x) => print('opt $Q $x'); }
extension type E(List<int> r) { int get a => r[0]; set a(int x) => r[0] = x; int operator [](int i) => r[i]; }
extension type F(List<int> r) implements E { void operator []=(int i, int x) { print('F[]= $i $x'); r[i] = x; } set a(int x) { print('F a $x'); r[0] = x; } int get a => (this as E).a + 100; }
extension type I<T>(List<T> r) { T get h => r.first; set h(T x) => r[0] = x; Type get t => T; }
extension type J<U>(List<U> r) implements I<U> { void both(U x) { h = x; print(h); } }
void main() {
  bx().p += 4; print(b.v); print(n); print(bx().p++); print(++bx().p); print(b.v); print(n);
  bx()[ix()] += 5; print(b.l); print(n); print(bx()[ix()]++); print(b.l); b[2] = 9; print(b[2]);
  <num>[].opt ??= 3; print(<num>[].opt ??= 4);
  final e = E([1, 2]); e.a += 5; e.a++; print(e.a); final f = F([1, 2]); f.a += 5; print(f.r); f[1] += 3; print(f[1]); f[0]++; print(f.r);
  final j = J<num>([1]); j.h = 2.5; j.h += 1; print(j.h); print(j.t); j.both(7); print(j.r.runtimeType);
  Box? nb; nb?.p += 1; print(nb?.p); nb = b; nb?.p -= 1; print(b.v); nb?[0] += 1; print(b.l);
  b..p = 3..p = 4..[0] = 8; print("${b.v} ${b.l}");
}
