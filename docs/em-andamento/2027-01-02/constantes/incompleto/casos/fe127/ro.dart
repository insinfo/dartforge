extension type const X(int i) { int call(int x) => x; }
typedef F = int Function(int);
T id<T>(T x) => x;
class C { const C(); int call(int x) => x; }
const c = C();
const C? nc = null;
const C? nd = C();
const x = X(1);
const c3 = [c, x];
class W { final Object? f; const W(this.f); }
main() {
  // Converted where the program runs.
  F g = x; F h = c; F i = const C(); F j = nc ?? c; F k = nd ?? c; F k2 = nd ?? id;
  final l = <F>[c, x, const C(), ...<C>[c], ...const <C>[c]];
  final m = {c: id, for (final F f in [c, const C()]) f: 1};
  print([g(1), h(2), i(3), for (final f in l) f(4), m.length, const W(c).f == c, j(5), k(6), k2(7)]);
}
