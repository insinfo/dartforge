// The `call` of an extension on a nullable type is the one that a value which may be null
// has: not that of the function, nor that of the class.
typedef F = int Function(int);

extension E on F? {
  String call(int x) => 'ext $x ${this == null}';
}

extension G on Function? {
  int call(int x, {int by = 10}) => x * by;
}

class K {
  int call(int x) => x + 100;
}

extension X on K? {
  String call(int x) => 'object $x ${this == null}';
}

extension P on num? {
  String call(int x) => 'num $x $this';
}

// What a getter gives is called.
typedef Text = String Function(String);
typedef Real = double Function(double);
typedef Two = int Function(int, int);
typedef Same = T Function<T>(T);

extension OnText on Text? {
  Text get call => this ?? (x) => 'none $x';
}

extension OnReal on Real? {
  dynamic get call => this ?? (double x) => -x;
}

extension OnTwo on Two? {
  K get call => K();
}

extension OnSame on Same? {
  S call<S>(S x, {required S y}) => this == null ? y : this!<S>(x);
}

extension OnBool on bool {
  Function get call => (int x) => this ? x : -x;
}

extension OnDouble on double? {
  Type Function<S>(S) get call => <S>(x) => S;
}

class Show {
  String call<T>(T x) => '$T $x';
}

extension OnString on String? {
  Show get call => Show();
}

extension First<T> on Set<T>? {
  T get call => this!.first;
}

extension Gen<T> on List<T> Function(T)? {
  List<T> call(T x, T y) => [...?this?.call(x), y];
}

extension type Wrapped(F? f) {}

extension type Own(F? f) {
  int call(int x) => 55;
}

extension OnOwn on Own? {
  String call(int x) => 'own $x';
}

F? top = (x) => x;
T id<T>(T x) => x;

class A {
  A([this.field, this._kept]);
  F? field;
  final F? _kept;
  static F? shared;
  F? get getter => field;
  F? method() => field;
  F? operator [](int i) => field;
  void run() {
    print(field(3));
    print(this.field(4));
    print(getter(5));
    print(_kept(6));
    if (_kept != null) print(_kept(7));
  }
}

class B extends A {
  B(super.field);
  void more() {
    print(super.field(8));
    print(super.getter(9));
  }
}

void both(F? f) {
  print(f(1));
  if (f != null) print(f(2));
  print(f.call(3));
  print(f?.call(4));
  print((f)(5));
  final String Function(int) torn = f.call;
  print(torn(6));
}

void bare(Function? f) {
  print(f(4));
  print(f(4, by: 3));
  print((f)(6));
  if (f is F) print(f(5));
}

void generic<S extends F?, U extends Function?, V extends K?, C>(
    S s, U u, V v, C c) {
  print(s(7));
  print(u(8));
  print(v(9));
  if (c is F?) print(c(10));
  if (s != null) print(s(11));
  if (v != null) print(v(12));
}

// What the getter gives has the type of a type variable.
void variables<S extends F, U extends K, V extends Same, W extends Function, D extends dynamic,
    Z extends S>(S s, U u, V v, W w, D d, Z z) {
  print([{s}(1) + 1, {u}(2) + 1, {w}(3) + 1, {d}(4) + 1, {z}(5) + 1]);
  print([{v}(6) is int, {v}<num>(7)]);
  final Set<U>? set = [null, {u}].last;
  print(set(8));
}

Future<void> waited(F? f, K? k) async {
  print((await Future.value(f))(13));
  print(f(await Future.value(14)));
  print(k(await Future.value(15)));
}

void main() async {
  for (final F? f in [(x) => x, null]) {
    both(f);
    top = f;
    A.shared = f;
    print(top(9));
    print(A.shared(10));
    final a = A(f, f);
    a.run();
    B(f).more();
    print(a.field(11));
    print(a.getter(12));
    print(a.method()(13));
    print(a[0](14));
    print([f].first(15));
    final record = (f, n: f);
    print(record.$1(16));
    print(record.n(17));
    generic<F?, Function?, K?, F?>(f, f, null, f);
    F? local;
    local = f;
    print(local(18));
    late final F? later;
    later = f;
    print(later(19));
    A? none = a;
    print(none?.field(20));
    none = f == null ? null : a;
    print(none?.field(21));
    print((f == null ? null : f)(22));
    print(Own(f)(23));
    Own? own = f == null ? null : Own(f);
    print(own(24));
  }
  bare(null);
  bare((int x) => 1);
  for (final K? k in [K(), null]) {
    print(k(1));
    if (k != null) print(k(2));
    print(k.call(3));
    print(k?.call(4));
    generic<F?, Function?, K?, int>(null, null, k, 1);
    await waited(null, k);
  }
  for (final int? i in [6, null]) {
    print(i(1));
  }
  for (final Text? t in [(x) => 'text $x', null]) {
    print(t('a'));
  }
  for (final Real? r in [(x) => x, null]) {
    print(r(2.5));
  }
  Two? two = [null, (int x, int y) => x].first;
  print(two(1));
  print([true(3), false(4)]);
  final double? z = [null, 1.5].first;
  print(z<num>(1));
  for (final Same? s in [id, null]) {
    print(s(1, y: 2));
    print(s<num>(1, y: 2).runtimeType == int);
  }
  final String? text = [null, 'a'].first;
  print([text(3), text<num>(3), 'b'([1])]);
  variables((int x) => x, K(), id, (int x) => -x, (int x) => x * 2, (int x) => x + 5);
  List<num> Function(num)? g = [null, (num x) => <num>[x]].first;
  print(g(1, 2.5));
  g = [null, (num x) => <num>[x]].last;
  print(g(1, 2.5));
  print(g(1, 2) is List<int>);
}
