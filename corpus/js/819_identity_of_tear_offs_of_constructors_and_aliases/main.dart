// The same constant from every place that makes it: a constant collection, a record, a default
// value, the initializer of a constant constructor, the type that the context asks for; and the
// tear-offs of constructors, also through generic type aliases and of extension types.
import 'lib.dart' as p;

typedef F = int Function(int);

T top<T>(T x) => x;

class Pair<X, Y> {
  Pair([this.x, this.y]);
  Pair.named();
  factory Pair.make() => Pair<X, Y>();
  factory Pair.other() = Pair<X, Y>.named;
  X? x;
  Y? y;
}

class Bounded<X extends num> {
  Bounded();
}

extension type Box<X>(X x) {
  Box.named(this.x);
  static T st<T>(T x) => x;
}

extension Ext on String {
  static T st<T>(T x) => x;
}

typedef Same<X, Y> = Pair<X, Y>;
typedef Swap<X, Y> = Pair<Y, X>;
typedef One<X> = Pair<X, X>;
typedef Ints = Pair<int, int>;
typedef Less<X extends int> = Bounded<X>;
typedef BoxOf<X> = Box<X>;

void show(String what, List<(Object?, Object?)> pairs) =>
    print('$what ${pairs.map((p) => '${identical(p.$1, p.$2)}/${p.$1 == p.$2}').join(' ')}');

const functions = <F>[top, Ext.st, Box.st, p.top, p.E.st];
const explicit = <Object>[top<int>, Ext.st<int>, Box.st<int>, p.top<int>, p.E.st<int>];
const byName = <String, F>{'top': top, 'ext': Ext.st};
const keys = <F>{top, Ext.st};
const record = (top<int>, f: Ext.st<int>);

class Holder {
  const Holder([this.f = Ext.st]) : g = f;
  const Holder.explicit([this.f = Ext.st<int>]) : g = top<int>;
  final F f;
  final F g;
}

class Mark {
  const Mark(this.f);
  final Object f;
}

@Mark(Ext.st<int>)
F optional([F f = Ext.st]) => f;
F named({F f = top}) => f;
F given([Object? f = Ext.st<int>]) => f as F;

void generic<S>() {
  show('types of a function', [
    (Pair<S, S>.new, Pair<S, S>.new), (Same<S, int>.new, Same<S, int>.new), (One<S>.new, One<S>.new),
    (Box<S>.new, Box<S>.new), (Ext.st<S>, Ext.st<int>)]);
}

void main() {
  F f0 = top, f1 = Ext.st, f2 = Box.st, f3 = p.top, f4 = p.E.st;
  final all = [f0, f1, f2, f3, f4];
  show('list', [for (var i = 0; i < all.length; i++) (all[i], functions[i])]);
  show('explicit list', [for (var i = 0; i < all.length; i++) (all[i], explicit[i])]);
  show('map and set', [(byName['top'], f0), (byName['ext'], f1), (keys.first, f0), (keys.last, f1)]);
  show('record', [(record.$1, f0), (record.f, f1)]);
  show('constructors', [
    (const Holder().f, f1), (const Holder().g, f1), (const Holder.explicit().f, f1), (Holder().f, f1),
    (const Holder(), const Holder(Ext.st)), (const Mark(Ext.st<int>), const Mark(Ext.st<int>))]);
  show('defaults', [(optional(), f1), (named(), f0), (given(), f1)]);
  show('assigned', [(f0 = Ext.st, f1), ((() => Ext.st as Object)(), Ext.st)]);
  List<F> list = [top, Ext.st, p.E.st];
  Map<int, F> map = {1: Box.st};
  show('elements', [(list[0], functions[0]), (list[1], f1), (list[2], f4), (map[1], f2)]);
  show('constructors of a class', [
    (Pair<int, String>.new, Pair<int, String>.new), (Pair<int, String>.named, Pair<int, String>.named),
    (Pair<int, String>.make, Pair<int, String>.make), (Pair<int, String>.other, Pair<int, String>.other),
    (Pair<int, String>.new, Pair<int, num>.new), (Pair.new, Pair.new), (Bounded<int>.new, Bounded<int>.new)]);
  Pair<int, String> Function() i1 = Pair.new, i2 = Pair.named;
  show('constructors by the context', [
    (i1, i1), (i1, Pair<int, String>.new), (i2, Pair<int, String>.named)]);
  show('aliases', [
    (Same<int, String>.new, Same<int, String>.new), (Same<int, String>.new, Pair<int, String>.new),
    (Swap<String, int>.new, Swap<String, int>.new), (Swap<String, int>.new, Pair<int, String>.new),
    (One<int>.new, One<int>.new), (One<int>.new, Pair<int, int>.new), (Ints.new, Ints.new), (Ints.new, Pair<int, int>.new),
    (Ints.named, Pair<int, int>.named), (Less<int>.new, Bounded<int>.new)]);
  show('generic aliases', [
    (Same.new, Same.new), (Same.new, Pair.new), (Swap.new, Swap.new), (Swap.new, Pair.new), (One.new, One.new),
    (Less.new, Less.new), (Less.new, Bounded.new)]);
  Pair<int, String> Function() a1 = Same.new, a2 = Swap.new;
  Pair<int, int> Function() a3 = One.new;
  show('aliases by the context', [
    (a1, i1), (a1, a1), (a2, i1), (a2, Swap<String, int>.new), (a3, One<int>.new)]);
  Box<int> Function(int) b1 = Box.new, b2 = BoxOf.new;
  show('extension types', [
    (Box<int>.new, Box<int>.new), (Box<int>.named, Box<int>.named), (b1, Box<int>.new), (BoxOf<int>.new, Box<int>.new),
    (b2, Box<int>.new)]);
  generic<int>();
}
