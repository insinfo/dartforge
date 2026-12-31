// ddc-wrong: dartdevc 3.6.2 names the type parameters of a generic function type T1, T2, ... in its text, where the VM writes Y0, Y1, ...; nothing else differs.
// prod-list-class: 1, 42: dart2js cannot be the reference, because it names type parameters as dartdevc does.
// Redirecting factories and constructor tear-offs of classes and extension
// types: defaults, inferred arguments, signatures, constants.
class C<T> { final T v; final int n; C(this.v, {this.n = 4}); factory C.a(T v, {int n}) = C<T>; factory C.l(T v) = D<T>; const factory C.k(T v) = Kc<T>; static List<X> mk<X>(X x) => [x]; Type get ty => T; }
class D<T> extends C<T> { D(T v) : super(v, n: 9); }
class Kc<T> implements C<T> { final T v; int get n => 0; Type get ty => T; const Kc(this.v); }
extension type E<T>(T r) { E.n(T a, [int b = 2]) : r = a; factory E.f(T a) => E(a); factory E.r(T a) = E<T>; factory E.r2(T a, [int b]) = E<T>.n; factory E.r3(T a) = E<T>.f; Type get t => T; static Type st<Z>() => Z; static int cnt = 0; static int bump() => ++cnt; }
extension type S<A, B>(Map<A, B> m) implements Map<A, B> { factory S.of(Map<A, B> m) = S<A, B>; factory S.sw(Map<A, B> m) = Tt<B, A>.u; Type get a => A; Type get b => B; }
extension type Tt<X, Y>(Map<Y, X> m) implements S<Y, X> { factory Tt.u(Map<Y, X> m) { print('u $X $Y'); return Tt(m); } }
extension type const Cc<T>(T v) { static const Cc<int> one = Cc(1); static const List<Cc<int>> all = [one, Cc(2)]; }
typedef AE<T> = E<List<T>>;
void main() {
  print('${C.a(1).n} ${C.a('x', n: 7).n} ${C.l(1.5).runtimeType} ${const C.k(3).runtimeType} ${C.mk(3).runtimeType}');
  final a = C<int>.a; print(a(3, n: 2).n); print(a(3).n); print(a.runtimeType); final g = C.a; print(g<String>('s').runtimeType); print(g.runtimeType);
  final e = E.new; print(e.runtimeType); print(e<num>(1).t); final ei = E<int>.new; print(ei(2).t); print(ei.runtimeType); final E<num> Function(num) ec = E.new; print(ec(1).t);
  print(E.n('q').t); print(E.r(1).t); print(E.r2(1, 5).r); print(E<num>.r3(3).t); final r2 = E<int>.r2; print(r2(8).r); print(r2.runtimeType); final r2g = E.r2; print(r2g('k').r); print(r2g.runtimeType);
  print(E.st<int>()); E.bump(); print(E.bump()); final b = E.bump; print(b()); E.cnt += 5; print(E.cnt++); print(E.cnt);
  final s = S<int, String>.sw({1: 'a'}); print(s.a); print(s.b); print(s.length); print(S.of({1: 2.5}).b); print(S.of({1: 2.5})[1]);
  print(AE<int>([1]).t); final ae = AE<int>.new; print(ae([2]).t); final aeg = AE.new; print(aeg.runtimeType);
  print(Cc.one.v); print(Cc.all.length); print(identical(Cc.one, 1)); print(identical(E<int>.new, E<int>.new)); print(E.bump == E.bump);
  const ck = C.new; print(ck<num>(1).ty); const dk = [C.l]; print(dk.first<num>(1).ty);
  print([1, 2].map(E.new).map((e) => e.r)); print([1, 2].map(E<int>.r).toList().runtimeType);
}
