// Constants made with the primary constructor of an extension type in every written form: with and
// without an import prefix, type arguments, `const`, an alias and the name `new`, at the top level, in
// a local, a field, a default value, an enum, an annotation, a literal and a pattern.
import 'lib.dart' as p;
import 'lib.dart' hide E;

extension type const E._(int v) {
  const E.two(int a) : this._(a);
}
const a = const E._(1);
const b = const P(2);
const c = const P.r(3);
const d = P.s(4);
const e = E.two(5);
const f = p.P(6);
const g = p.P.r(7);
const h = G<int>(8);
const i = p.G<int>(9);
const j = AP(10);
const k = p.AP.new(11);
const l = AG<int>(12);
const m = const p.G<int>(13);
const n = const p.P.new(14);
const o = Q(15);
const q = Q.new(16);
const r = const p.Q.new(17);
const s = P.new;
const t = p.Q.new;
const u = p.AP.new;
const w = G<int>.new;
@P(1)
@P.r(2)
@p.P(3)
@G<int>(4)
@Q.new(5)
@E._(6)
void main() {
  print([a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, q, r]);
  print(s(1).v + t(2).v + u(3).v + w(4).v);
  print(const [P(1), P.new(2)]);
  print(const {P(1), 2, P(3)});
  print(const <P, int>{P(1): 1, P(2): 2});
  more();
}

class H {
  final Object? o;
  const H([this.o = const P(1)]);
  const H.a(int i) : o = const P(2);
  const H.b(P q) : o = q;
  static const P s = P.new(3);
}

enum En {
  one(P(1)),
  two(p.P.new(2));

  final P v;
  const En(this.v);
}

void defaults([P a = const p.P(4), G<int> b = const G(5)]) {
  print([a, b]);
}

void more() {
  const a = p.P(1);
  const b = G<int>(2);
  const c = p.G<int>(3);
  const e = AP(4);
  const f = p.AP.new(5);
  const g = E._(6);
  const h = Q.new(7);
  const i = p.P.r(8);
  print([a, b, c, e, f, g, h, i]);
  print([const H().o, const H.a(1).o, const H.b(P(3)).o, H.s, En.two.v]);
  print(const [p.P(1), G<int>(2), p.G<int>(3), AP(4), E._(5), P.s(6)]);
  for (final x in const [P(1)]) print(x);
  switch (3 as dynamic) {
    case const P(3):
      print('three');
    default:
      print('other');
  }
  print(identical(const P(1), const p.P.new(1)));
  print(identical(P.new, p.P.new));
  defaults();
}
