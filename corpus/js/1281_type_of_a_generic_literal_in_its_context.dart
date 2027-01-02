// A context says something about a generic function literal only with as many type
// parameters as the literal, for which the literal has its own. Any other context
// leaves the parameters without a type `dynamic`, and the literal is instantiated.
typedef Gen = S Function<S>(S);
typedef Pair = S Function<S>(S, List<S>);

Object? last;

void nonGeneric(bool b) {
  num Function(int) f = <T>(T x) => x;
  print('${f is int Function(int)} ${f(1)}');
  int Function(int, int) g = <T>(T x, y) => x;
  print('${g is int Function(int, String)} ${g(2, 3)}');
  g = b ? (<T>(T x, y) => x) : (<T>(T x, y) => x);
  print('${g is int Function(int, String)} ${g(4, 5)}');
  g = (b ? (<T>(T x, y) => x) : null)!;
  print('${g is int Function(int, String)} ${g(6, 7)}');
  Object? Function(int, {int k}) h = <T>(T x, {k}) => <T>[x];
  print('${h is List<int> Function(int, {String k})} ${h(8)}');
  void Function(int) v = <T>(T x) => last = x;
  print('${v is int Function(int)}');
  v(9);
  print(last);
  v = <T>(T x) {
    last = <T>[x];
  };
  print('${v is Null Function(int)}');
  v(10);
  print('$last ${last is List<int>}');
  Object Function(int) later = <T>(T x) async => x;
  print(later is Future<int> Function(int));
  Object Function(int) many = <T>(T x) sync* {
    yield x;
  };
  print(many is Iterable<int> Function(int));
}

void generic() {
  Gen f = <T>(x) => x;
  print('${f is int Function<T>(int)} ${f(1)} ${f('a')}');
  Object g = f;
  print('${g is Gen} ${g is Object? Function<T>(Object?)}');
  Pair h = <T>(x, all) => all.isEmpty ? x : all.first;
  g = h;
  print('${g is Object? Function<T>(Object?, List<Object?>)} ${h(1, [2])}');
  Object Function<S>(S) list = <T>(x) => [x];
  g = list;
  print('${g is List<T> Function<T>(T)} ${list<num>(3) is List<num>}');
  S Function<S extends num>(S) bounded = <T extends num>(x) => x;
  g = bounded;
  print('${g is num Function<T extends num>(num)} ${bounded(1.5)}');
  S Function<S>(S, {required List<S> all}) named = <T>(x, {required all}) => all.last;
  g = named;
  print('${g is Object? Function<T>(Object?, {required List<Object?> all})}');
  print(named('a', all: ['b', 'c']));
}

R enclosing<A, R>(A a, R r) {
  S Function<S>(S, A) f = <T>(x, y) {
    print('${<T>[x] is List<String>} ${[y] is List<num>}');
    return x;
  };
  Object g = f;
  print('${g is T Function<T>(T, A)} ${g is T Function<T>(T, Object?)}');
  print(f('s', a));
  return (<T>(T x, y) => x)<R>(r, a);
}

void main() {
  nonGeneric(true);
  generic();
  print(enclosing(1, 'r'));
  print(enclosing(2.5, null));
  final all = <Gen>[<T>(x) => x, <T>(x) { return x; }];
  print(all.map((f) => f(5)).toList());
  Object o = all.last;
  print(o is Object? Function<T>(Object?));
}
