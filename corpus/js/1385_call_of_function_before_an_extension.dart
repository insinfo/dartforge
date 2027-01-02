// `Function` has its own `call`, also through the bound of a type variable and in a
// promoted value. The one of an extension on `Function?` is for what may be null.
extension G on Function? {
  int call(int x, {int by = 10}) => x * by;
}

typedef F = int Function(int);

extension OnF on F? {
  String call(int x) => 'ext $x';
}

extension Of<T> on Set<T> {
  T get call => first;
}

class Box<T> {
  Box(this.v);
  final T v;
  T m() => v;
  T operator [](int i) => v;
}

int neg(int x, {int by = 1}) => -x * by;
int inc(int x) => x + 1;

void bounds<W extends Function, D extends Function?, S extends W>(
    W w, D d, S s) {
  print([w(3), (w)(3), s(3), w(3, by: 2)]);
  print([d(3), (d)(3), d(3, by: 2)]);
  print([w.call(3), s.call(3), w.call(3, by: 2)]);
  final a = w.call, b = s.call, c = d.call, e = d?.call;
  print([a(3), b(3), c(3), e?.call(3)]);
  print([d.call(3), d?.call(3), (d as Function)(3)]);
  if (d != null) {
    final f = d.call;
    print([d(3), d.call(3), f(3)]);
  }
  print([
    {w}(3),
    {d}(3),
    {s}(3)
  ]);
  print([
    Box(w).v(3),
    Box(d).v(3),
    Box(w).m()(3),
    Box(w)[0](3),
    {w}.first(3)
  ]);
  print((d as D)!(3));
  final W v;
  v = w;
  print([v(3), (w == s ? w : s)(3), (<T extends Function>(T t) => t(3))(w)]);
  w..call(3);
  if (w case Function(call: final g)) print(g(3));
}

void promoted<W extends Function, C>(C c, Object o) {
  if (c is Function) print([c(3), c.call(3)]);
  if (c is Function?) print([c(3), c.call(3)]);
  if (c is W) print([c(3), c.call(3)]);
  if (o is W) print([o(3), o.call(3)]);
}

void plain(Function f, Function? n) {
  print([f(3), f.call(3), f.call(3, by: 2)]);
  final a = f.call, b = n.call, c = n?.call;
  print([a(3), b(3), c?.call(3)]);
  print([n(3), n.call(3), n?.call(3), n!(3), n!.call(3)]);
  if (n != null) print([n(3), n.call(3)]);
}

void typed<W extends F, D extends F?>(W w, D d) {
  final a = w.call, b = d.call, c = d?.call;
  print([a(3), b(3), c?.call(3)]);
  print([w(3), w.call(3), d(3), d.call(3), d?.call(3), d!(3)]);
  if (d != null) print([d(3), d.call(3)]);
}

Future<void> waited<W extends Function>(Future<W> w) async {
  print([(await w)(3), (await w).call(3)]);
}

void main() async {
  bounds<Function, Function?, Function>(neg, neg, neg);
  promoted<Function, Object>(neg, neg);
  plain(neg, neg);
  typed<F, F?>(inc, inc);
  await waited<Function>(Future.value(neg));
}
