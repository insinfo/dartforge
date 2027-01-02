// `f.call(…)` where `f` is of a type variable whose bound is `Function`, with no extension
// that declares a `call`.
Object? read<W extends Function, S extends W>(W w, S s) => [
      w.call(3),
      s.call(3, by: 2),
      w.call(3).isNegative,
    ];

Object? promoted<D extends Function?, C>(D d, C c) => [
      d?.call(3),
      d!.call(4),
      if (d != null) d.call(5),
      if (c is Function) c.call(6, by: 2),
    ];

Object? listed<W extends Function>(List<W> all) {
  all.first..call(1);
  final calls = [for (final f in all) f.call];
  return [for (final c in calls) c(7), for (final f in all) f.call(8)];
}

class Holder<W extends Function> {
  Holder(this.f);
  final W f;
  Object? run() => f.call(9);
}

int neg(int x, {int by = 1}) => -x * by;

void main() {
  print(read<Function, Function>(neg, neg));
  print(promoted<Function?, Object>(neg, neg));
  print(promoted<int Function(int, {int by}), Object>(neg, neg));
  print(listed<Function>([neg, (int x) => x]));
  print(Holder(neg).run());
}
