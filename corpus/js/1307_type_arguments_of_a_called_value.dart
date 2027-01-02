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

extension type Inner<X extends int Function(int)>(X f) implements Wrap {
  G get other => <T>(T x) => 'other $X $T';
}

extension type Any(int Function(int) f) {
  Function get call => <T>(a, [T? b]) => 'any $T $a $b';
}

extension type Untyped(int Function(int) f) {
  Function get call => (int x) => x + f(1);
  dynamic get other => (int x) => x + f(2);
}

extension type Given<R>(R Function(int) f) {
  R Function(int) get call => f;
}

extension type Self<F extends Function>(F f) {
  F get call => f;
}

extension HeldCall<F extends Function> on Held<F> {
  F get call => f;
}

class Held<F> {
  final F f;
  Held(this.f);
}

extension on int Function(int)? {
  G get call => <T>(T x) => 'null $T';
}

extension type Plain(G f) {
  int Function(int) get call => (int x) => x + 1;
}

extension type Same(G call) {}

void plain<F extends int Function(int), D extends dynamic>(F f, D d) {
  print([f(1), f.call(2), (f)(3)]);
  print(d.call(4));
}

class Keeper {
  final Wrap w;
  final int Function(int)? n;
  Keeper(this.w, this.n);
  void run() => print([w('a'), this.w<num>(1), n('a'), this.n<num>(1)]);
}

void wrapped<E extends Wrap, D extends int Function(int)?>(E e, D d) {
  print([e('a'), e<num>(1), d('a'), d<num>(1)]);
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
  final int Function(int) twice = (x) => x * 2;
  final inner = Inner<int Function(int)>(twice);
  print([inner('a'), inner<num>(1), inner.other('a'), [inner][0]('a')]);
  print([Any(twice)(1), Any(twice)(1, 'b'), Any(twice)<String>(1)]);
  print([Self(g)(1), Self<G>(g)<num>(1), Self(twice)(2), Held(g)('a'), Held(g)<num>(1)]);
  print([Given<int>(twice)(4), Given<num>(twice).call(5)]);
  print([Untyped(twice)(1), Untyped(twice).other(1)]);
  wrapped<Wrap, int Function(int)?>(Wrap(twice), twice);
  final keeper = Keeper(Wrap(twice), twice)..run();
  print([keeper.w('a'), keeper.w.call('a'), keeper.n<num>(1), keeper.n.call('a')]);
  final record = (Wrap(twice), n: keeper.n);
  print([record.$1('a'), record.$1<num>(1), record.n('a'), record.n.call<num>(1)]);
}
