// Two closures are equal when they are tear-offs of one method on one object.
// Two evaluations of a function expression are not, whatever they capture, nor
// are two tear-offs of an extension member on one object.
class C {
  int m() => hashCode;
  Object Function() get lambda => () => this;
}

extension E on Object {
  int k() => hashCode;
  S g<S>(S x) => '$this' == '' ? x : x;
}

extension type T(Object o) {
  int q() => o.hashCode;
}

Object? Function() capture(Object? x) => () => x;
Object? Function() captureNumber(int x) => () => x;
Object? Function() captureTwo(Object? x, Object? y) => () => [x, y];
bool eq(Object? a, Object? b) => a == b;

void main() {
  final c = C(), t = T(c);
  print([
    eq(c.m, c.m),
    c.m.hashCode == c.m.hashCode,
    {c.m, c.m, C().m}.length
  ]);
  print([
    eq(capture(c), capture(c)),
    eq(capture(null), capture(null)),
    eq(capture('a'), capture('a'))
  ]);
  print([eq(captureNumber(1), captureNumber(1)), eq(captureTwo(c, c), captureTwo(c, c))]);
  print([
    eq(c.lambda, c.lambda),
    {capture(c), capture(c)}.length
  ]);
  final f = capture(c), k = c.k, q = t.q, g = c.g;
  print([eq(f, f), eq(k, k), eq(q, q), eq(g, g)]);
  print([
    eq(c.k, c.k),
    eq(t.q, t.q),
    eq(c.g, c.g),
    {c.k, c.k, t.q, t.q}.length
  ]);
  final int Function(int) a = c.g, b = c.g;
  print([eq(a, a), eq(a, b), eq(g<int>, g<int>), eq(g<int>, g<num>)]);
}
