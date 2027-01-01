// The list of the values of an enum is a constant wherever a constant may be written: through an
// alias, a prefix, an implicit list of an enhanced enum, a default value, an initializer of a
// constant constructor, a pattern and an annotation. So is a static function of an extension that
// comes through a prefix.
import 'dart:math' as math;
import 'shades.dart' as p;
import 'shades.dart' show Shade;

enum E { a, b }

enum G<T> {
  x<int>(1),
  y<String>('s');

  const G(this.v);
  final T v;
  static const all = values;
}

mixin M {
  int get twice => 2;
}

enum W with M implements Comparable<W> {
  one,
  two;

  int compareTo(W o) => index - o.index;
}

typedef S = E;

class A {
  final Object o;
  const A(this.o);
  const A.named({this.o = E.values});
}

class B extends A {
  final List<E> l;
  const B([List<E> l = S.values])
      : l = l,
        super(E.values);
  const B.more()
      : l = E.values,
        super(p.Tint.values);
  const B.redirect() : this(S.values);
}

@A(E.values)
extension type const X(List<E> v) {
  static const all = X(E.values);
}
const spread = [...E.values, ...?p.Shade.values],
    sets = {...E.values},
    maps = {E.values: S.values, for2: 1};
const for2 = [if (true) ...G.values else ...W.values];
const cond = true ? E.values : p.Shade.values,
    same = identical(E.values, S.values),
    eq = E.values == S.values,
    nn = E.values ?? 1;
const rec = (E.values, name: p.Shade.values),
    typed = <List<E>>[E.values],
    cast = E.values as List<E>,
    test = E.values is List<E>;
String f([List<E> l = E.values, List<Shade>? s = p.Tint.all]) => '$l $s';
String g({List<W> l = W.values}) => '$l';
void main() {
  const local = E.values, viaPrefix = p.Shade.values, both = p.Tint.pairs;
  print([spread, sets, maps, for2]);
  print([cond, same, eq, nn, rec, typed, cast, test]);
  print([local, viaPrefix, both, G.all, W.values]);
  print([
    const A.named().o,
    const B().l,
    const B().o,
    const B.more().o,
    const B.redirect().l,
    X.all
  ]);
  print(f());
  print(g());
  switch (E.values as Object) {
    case E.values:
      print('case');
    default:
      print('no');
  }
  print(switch (p.Shade.values as Object) {
    p.Shade.values => 'pattern',
    _ => 'no'
  });
  const twice = p.Value.twice, base = p.Value.base;
  print([twice(base), const Holder().action(base), p.defaultShade.code]);
  const sdk = [Duration.secondsPerMinute, DateTime.january, math.pi];
  print(sdk);
}

class Holder {
  final int Function(int) action;
  const Holder() : action = p.Value.twice;
}
