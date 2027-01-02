// The elements of a spread literal are converted; those of another collection are not (FE176).
typedef F = int Function(int);
T id<T>(T x) => x;
class C { const C(); int call(int x) => x; }
main() {
  final cs = [const C()];
  final dynamic d = <F>[...[C(), id]];
  print(<F>[...[C()], ...{id}, for (final c in cs) ...[c], ...d, ...?d]);
  print(<F, int>{...{C(): 1}});
}
