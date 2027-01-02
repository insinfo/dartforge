typedef F = int Function(int);
typedef G = T Function<T>(T);
T id<T>(T x) => x;
class C { const C(); int call(int x) => x; }
class N { const N(); }
const c = C();
extension type const X(C c) implements C {}
main() {
  final List<C> cs = [c];
  final List<G> gs = [id];
  final dynamic d = cs;
  final List<dynamic> ds = [id<int>];
  print(<F>[...cs]);
  print(<F>{...cs});
  print(<F, int>{...{c: 1}});
  print(<F, int>{...<C, int>{c: 1}});
  print(<int, F>{...<int, C>{1: c}});
  print(<F>[...gs]);
  print(<F>{...gs});
  print(<F, int>{...<G, int>{id: 1}});
  print(<Function>[...cs]);
  print(<F>[...<X>[X(c)]]);
  print(<F>[...<N>[N()]]);
  print(<F>[if (d != null) ...cs else ...gs]);
  print(<F>[for (final x in cs) ...[x]]);
  print(<F>[for (final x in gs) ...[x]]);
  print(<F>[...ds]);
  print(<F>[...?d]);
  print(<F>[...[c], ...{id}]);
  final List<F> l = [...cs];
  final List<F> m = [...gs];
  const k = <F>[...<G>[id]];
  const k2 = <F>[...[id]];
}
