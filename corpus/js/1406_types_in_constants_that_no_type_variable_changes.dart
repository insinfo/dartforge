// The type arguments of a constant are those after its aliases: `E<Q<T>>` is `E<int>` where
// `Q` does not use its parameter, also where the code of the constant cannot read `T`, as
// the default value of a closure. In the initializers of a constant constructor `E<T>` has
// the type argument of the object.
class E<X> {
  const E();
  Type get type => E<X>;
}

class V {
  const V(this.v);
  final Object? v;
}

typedef Q<X> = int;
typedef S<X> = List<X>;
typedef G<X> = E<int>;
extension type W<X>(int i) {}

class Defaults<T> {
  Object? field = ([Object? o = E<Q<T>>]) => o;

  Object? local() {
    h([Object? o = E<Q<T>>]) => o;
    return h();
  }

  Object? named() {
    h({Object? o = E<List<Q<T>>>}) => o;
    return h();
  }

  Object? alias() {
    h([Object? o = Q<T>]) => o;
    return h();
  }

  Object? closure() => (([Object? o = E<W<T>>]) => o)();
}

extension OnList<T> on List<T> {
  Object? m([Object? o = E<Q<T>>]) => o;
  Object? list() => const [E<Q<T>>];
}

extension type Box<T>(int i) {
  Object? m([Object? o = E<Q<T>>]) => o;
}

class Factory<T> {
  Factory._(this.v);
  factory Factory() => Factory._(const [E<Q<T>>]);
  factory Factory.local() {
    h([Object? o = E<Q<T>>]) => o;
    return Factory._(h());
  }
  final Object? v;
}

class Initializers<T> {
  const Initializers()
      : type = E<T>,
        alias = E<S<T>>,
        creation = const E<int>(),
        by_alias = const G<T>(),
        test = 1 is T,
        cast = 1 as Q<T>,
        pair = (E<T>, E<Q<T>>),
        nested = const V(E<Q<T>>),
        same = identical(E<T>, E<int>);
  final Object? type, alias, pair, cast;
  final E<int> creation, by_alias;
  final V nested;
  final bool test, same;
}

class Redirecting<T> {
  const Redirecting(this.v);
  const Redirecting.b() : this(E<T>);
  final Object? v;
}

class Above<T> extends Redirecting<List<T>> {
  const Above() : super(E<T>);
  const Above.b() : super.b();
}

extension type const Wrapped<T>._(Object? i) {
  const Wrapped.b() : this._(E<T>);
}

enum OfValues<T> {
  a<int>(),
  b<String>();

  const OfValues() : v = E<T>;
  final Object? v;
}

class Fields<T> {
  final Object? type = E<T>;
  final Object? list = [E<T>, E<Q<T>>];
}

mixin Mixed<T> {
  final Object? type = E<T>;
}

class WithMixed extends Object with Mixed<int> {}

Object? function<T>() {
  const a = E<Q<T>>;
  const b = [E<W<T>>, Q<T>];
  const c = <Q<T>>{1};
  const d = <Q<T>, W<T>?>{1: null};
  const e = 1 is Q<T>;
  const f = false ? <Object>[E<T>] : 1;
  const E<T> g = E();
  const h = <void Function<U extends List<U>>(U)>[];
  return [a, b, c, d, e, f, g.type, h];
}

void main() {
  final defaults = Defaults<String>();
  print((defaults.field as Function)());
  print([defaults.local(), defaults.named(), defaults.alias(), defaults.closure()]);
  print(['a'].m());
  print(['a'].list());
  print(Box<String>(1).m());
  print([Factory<String>().v, Factory<String>.local().v]);
  const i = Initializers<int>();
  const s = Initializers<String>();
  for (final x in [i, s, Initializers<double>()]) {
    print([x.type, x.alias, x.creation.type, x.by_alias.type]);
    print([x.cast, x.pair, x.nested.v, x.same]);
  }
  print([i.test, s.test]);
  print([const Redirecting<int>.b().v, Redirecting<String>.b().v]);
  print([const Above<int>().v, const Above<int>.b().v, Above<String>.b().v]);
  print(const Wrapped<int>.b().i);
  print([for (final x in OfValues.values) x.v]);
  print([Fields<int>().type, Fields<String>().list, WithMixed().type]);
  print(function<String>());
}
