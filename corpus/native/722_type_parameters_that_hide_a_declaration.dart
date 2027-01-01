// A type parameter read as a value, with a name that a declaration around it
// also has: a class, an alias, a variable, a parameter (N193).
typedef Q<T extends num> = Map<T, int>;

class R {}

class Base<Q, R> {
  Type get q => Q;
  Type get r => R;
  Type m<R>() => R;
  bool t(Object? o) => o is Q;
  Object c() => <Q>[];
  static Type s<Q>() => Q;
}

Type top<Q>() => Q;

class R2<R> {
  Type get i => R;
}

extension type X<Q>(int v) {
  Type get q => Q;
}
mixin M<R> {
  Type get w => R;
}

class N with M<String> {}

extension Ext<Q> on List<Q> {
  Type get q => Q;
  Type Function() get later => () => Q;
}

int F = 1;
Type hidden<F>() => F;

class Down extends Base<bool, int> {
  Type own<Q>() => Q;
  bool same<F>() => F == int && Q != F;
}

class Q0<Q> {
  final Type t = Q;
  late final Type u = Q;
  static final int n = F;
  Iterable<Type> get all sync* {
    yield Q;
    yield (<F>() => F)<Q>();
  }

  Future<Type> get soon async => await Future.value(Q);
}

void main() async {
  final b = Base<String, num>();
  print([
    b.q,
    b.r,
    b.m<bool>(),
    b.t('a'),
    b.t(1),
    b.c().runtimeType,
    Base.s<double>()
  ]);
  print([top<bool>(), R2<String>().i, X<String>(1).q, N().w]);
  Type local<Q>() => Q;
  print(local<num>());
  print([<int>[].q, <num>[].later(), hidden<double>(), F]);
  print([Down().own<num>(), Down().same<int>(), Down().q]);
  final o = Q0<String>();
  print([o.t, o.u, Q0.n, o.all.toList(), await o.soon]);
  var K = 5;
  Type inner<K>(int K0) => K;
  print([K, inner<int>(K)]);
}
