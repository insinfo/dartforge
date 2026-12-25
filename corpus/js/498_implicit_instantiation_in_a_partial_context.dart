// The implicit instantiation of a generic function follows the inference of
// its type against the context, also where the context is not known yet:
// `build(P.new, 16)`. The lower bound that a parameter gives wins over the
// upper bound of the result: in `P<num> Function(int) f = P.new;`, `f(1)` is
// a `P<int>`.
class P<T> {
  final T value;
  P(this.value);
  P.named(this.value, {T? other});
  factory P.made(T value) = P<T>;
  static P<S> of<S>(S value) => P<S>(value);
}

class Two<A, B> {
  final A a;
  final B b;
  Two(this.a, this.b);
}

class Bounded<T extends num> {
  final T value;
  Bounded(this.value);
}

typedef Listed<T> = P<List<T>>;

P<T> make<T>(T value) => P<T>(value);
P<List<T>> many<T>(T a, [T? b]) => P(<T>[a, if (b != null) b]);
T same<T>(T value) => value;
P<T> bounded<T extends num>(T value) => P<T>(value);
P<T> nothing<T>() {
  print('nothing $T');
  return P<T>(null as dynamic);
}

class Maker {
  P<T> make<T>(T value) => P<T>(value);
  R build<A, R>(R Function(A) f, A value) => f(value);
}

class Callable {
  P<T> call<T>(T value) => P<T>(value);
}

R build<A, R>(R Function(A) f, A value) => f(value);
R buildLast<A, R>(A value, R Function(A) f) => f(value);
R only<R>(R Function(int) f) => f(1);
R two<A, B, R>(R Function(A, B) f, A a, B b) => f(a, b);
R named<A, R>({required R Function(A) f, required A value}) => f(value);
R optional<A, R>(A value, [R Function(A)? f]) => f!(value);
void apply<A>(A Function(A) f, A value) => print('$A ${f(value)}');
B Function(A) compose<A, B, C>(C Function(A) f, B Function(C) g) =>
    (a) => g(f(a));

void show(Object? o) => print('${o.runtimeType}');

void main() {
  P<T> local<T>(T value) => P<T>(value);
  final maker = Maker();

  print('-- a parameter not known yet');
  final P<num> a1 = build(P.new, 16);
  final P<num> a2 = build(make, 16);
  final P<num> a3 = build(P.of, 16);
  final P<num> a4 = build(maker.make, 16);
  final P<num> a5 = build(local, 16);
  final P<num> a7 = build(P.named, 16);
  final P<num> a8 = build(P.made, 16);
  final P<num> a9 = maker.build(P.new, 16);
  final P<num> a10 = buildLast(16, make);
  final P<num> a11 = named(f: make, value: 16);
  final P<num> a12 = optional(16, make);
  final P<num> a13 = build(bounded, 16);
  final Bounded<num> a14 = build(Bounded.new, 16);
  final P<List<num>> a15 = build(Listed.new, [16]);
  [a1, a2, a3, a4, a5, a7, a8, a9, a10, a11, a12, a13, a14, a15].forEach(show);

  print('-- nothing known');
  show(build(P.new, 16));
  show(build(make, 's'));
  show(buildLast(16, P.new));
  show(build(many, 1));
  show(build(Bounded.new, 1));
  show(two(Two.new, 1, 's'));
  final Two<num, Object> pair = two(Two.new, 1, 's');
  show(pair);
  apply(same, 1);
  apply(same, 's');

  print('-- the arguments written');
  show(build<int, P<num>>(P.new, 16));
  show(build<int, P<num>>(make, 16));
  show(build<int, P<num>>(maker.make, 16));
  show(build<int, P<num>>(local, 16));
  show(build<int, P<Object?>>(P.of, 16));
  show(build<int, P<num>>(bounded, 16));
  show(build<int, P<List<Object>>>(many, 16));
  show(build<List<int>, P<Iterable<num>>>(Listed.new, [16]));
  show(maker.build<int, P<num>>(P.new, 16));
  show(two<int, String, Two<num, Object>>(Two.new, 1, 's'));
  show(named<int, P<num>>(f: P.new, value: 16));

  print('-- the result known');
  final P<num> c1 = only(P.new);
  final P<num> c2 = only(make);
  final P<Object> c3 = only(maker.make);
  final P<List<num>> c4 = only(many);
  [c1, c2, c3, c4].forEach(show);

  print('-- a context written');
  final P<num> Function(int) d1 = P.new;
  final P<num> Function(int) d2 = make;
  P<num> Function(int) d3 = maker.make;
  P<Object?> Function(int) d4 = local;
  const P<num> Function(int) d5 = make;
  const P<num> Function(int) d6 = P.new;
  final P<int> Function() d7 = nothing;
  d3 = P.of;
  for (final f in [d1, d2, d3, d4, d5, d6]) {
    show(f(1));
  }
  d7.runtimeType;
  final P<num> Function(int) d8 = (true ? make : make);
  show(d8(1));
  P<num> Function(int) returned() => make;
  show(returned()(1));
  final list = <P<num> Function(int)>[P.new, make, maker.make];
  for (final f in list) {
    show(f(1));
  }
  final ({P<num> Function(int) f}) record = (f: make);
  show(record.f(1));
  show(compose(make<int>, (P<int> p) => p.value)(3));

  print('-- the call of an object');
  final P<num> Function(int) e1 = Callable();
  show(e1(1));
  final P<num> e2 = build(Callable().call, 16);
  show(e2);
  show(build<int, P<num>>(Callable(), 16));
  final object = Callable();
  final P<num> Function(int) e3 = object;
  show(e3(1));
}
