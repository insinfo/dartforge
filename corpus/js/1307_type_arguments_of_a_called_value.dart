// The call of a value passes the type arguments that were written or inferred, whatever the
// type of the value is: a type variable, or that of an object whose `call` is a getter.
typedef G = String Function<T>(T);

class Show {
  String call<T>(T x) => 'show $T $x';
}

void variable<F extends G>(F f) {
  print(f(1));
  print(f<num>(1));
  print(f.call(2.5));
  print(f.call<Object>('a'));
  print((f)([1]));
  final h = f;
  print(h({'a': 1}));
}

void second<F extends G, H extends F>(H f) {
  print([f(true), f.call(null)]);
}

void object<S extends Show>(S s) {
  print([s(1), s.call(2.5), s<num>(3)]);
}

void promoted(Object o, Object? p) {
  if (o is G) print([o(1), o.call('b'), o<num>(2)]);
  if (p is Show) print([p(1), p.call('b'), p<num>(2)]);
}

class Holder<F extends G> {
  final F f;
  Holder(this.f);
  void run() {
    print([f(1), this.f(2.5), f.call('c')]);
    print([this.f<Object>(1), (this.f)(null)]);
  }
}

extension on bool {
  G get call => <T>(T x) => '$this $T';
}

extension Two<X> on List<X> {
  String Function<T>(T, X) get call => <T>(T x, X y) => '$T $X $x $y';
}

extension type Wrap(int Function(int) f) {
  G get call => <T>(T x) => 'wrap $T ${f(1)}';
}

extension type Plain(G f) {
  int Function(int) get call => (int x) => x + 1;
}

extension type Same(G call) {}

void plain<F extends int Function(int), D extends dynamic>(F f, D d) {
  print([f(1), f.call(2), (f)(3)]);
  print(d.call(4));
}

void main() {
  final G g = <T>(T x) => '$T $x';
  variable(g);
  variable<G>(Show().call);
  second<G, G>(g);
  object(Show());
  promoted(g, Show());
  Holder(g).run();
  print([true(3), false<num>(3)]);
  print([[1](3.5, 2), [1.5]<num>(3, 2.5)]);
  print([Wrap((x) => x * 7)('a'), Wrap((x) => x * 7)<Object>('a')]);
  print(Plain(g)(4));
  print([Same(g)(1), Same(g).call(2.5), Same(g)<num>(1)]);
  plain((int x) => x * 2, (int x) => x * 3);
}
