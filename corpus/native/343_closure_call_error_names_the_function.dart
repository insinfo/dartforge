// The error of a closure call with the wrong arguments names the function and
// gives its signature as declared.
import 'dart:async';

typedef Id = R Function<R>(R);

extension Ex<T> on List<T> {
  T pick<S>(int i, S s) => this[i];
  static int st(int a) => a;
  Function operator <<(int i) => (T a) => a;
}

extension type X<T>(T i) {
  X.two(this.i, int b) {
    kept = (int a) => a;
  }
  factory X.fact(T i) => X(i);
  T ex(T a) => a;
  static int st(int a) => a;
}

Function? kept;

int keep(Function f, int a) {
  kept = f;
  return a;
}

class C<T> {
  final int v;
  late final l = (T a) => a;
  static final sf = (String x) => x;

  C([this.v = 0]);
  C.named(int a) : v = keep((int a) => a, a) {
    int local(int b, {required int c, T? d}) => b;
    if (a == 1) kept = local;
  }
  factory C.fact(T x) => C();
  factory C.redir(int x) = C.named;

  Function operator +(int o) => (int a) => a;
  set y(int v) => kept = (int a) => a;
  Future<Function> later() async => (T a) => a;
  Iterable<Function> all() sync* {
    yield (T a) => a;
  }

  T m(T x, [List<T>? y]) => x;
  S g<S extends num>(T x, S y, {Id? f}) => y;
}

class D<U, V> extends C<List<U>> {
  Function get sup => super.m;
  @override
  List<U> m(List<U> x, [List<List<U>>? y, V? z]) => x;
  Function fn<Q extends U>() => <R, S extends Q>(R r, Q q, V v) => r;
}

mixin Mi<T> {
  int mm(int a, FutureOr<T> b) => a;
}

mixin Mu {}

class A2 = C<int> with Mu, Mi<String>;

T outer<T>(T v) {
  S inner<S>(S a, T b) => a;
  t('inner', inner);
  t('closure in it', <A>(A a, T b, X Function<X>(X, A) f) => a);
  return v;
}

int in$name(int a$b) {
  int in$ner(int x) => x;
  t('dollar', in$ner);
  int async(int x) => x;
  t('async', async);
  int clo1(int _x24_) => _x24_;
  t('clo1', clo1);
  int a_x24_b(int x) => x;
  t('a_x24_b', a_x24_b);
  return 1;
}

T id<T>(T x) => x;

void t(String name, Object? f) {
  try {
    print('$name: ${(f as dynamic)()}');
  } on NoSuchMethodError catch (e) {
    print('$name: ${'$e'.replaceFirst('NoSuchMethodError: ', '')}\n');
  }
}

Future<void> main() async {
  t('extension', <int>[].pick);
  t('static of an extension', Ex.st);
  t('operator of an extension', <int>[] << 1);
  t('extension type', X.new);
  t('extension type, instantiated', X<int>.new);
  t('named', X.two);
  t('factory', X.fact);
  t('method', X(1).ex);
  t('static', X.st);
  X.two(1, 2);
  t('closure in a constructor', kept);

  t('constructor', C<int>.named);
  t('factory', C.fact);
  t('redirecting factory', C.redir);
  t('operator', C<int>() + 1);
  C<int>().y = 1;
  t('setter', kept);
  C<int>.named(1);
  t('local of a constructor', kept);
  C<int>.named(2);
  t('initializer', kept);
  t('late field', C<int>().l);
  t('static field', C.sf);
  t('async', await C<int>().later());
  t('sync*', C<int>().all().first);
  t('method', C<int>().m);
  t('generic method', C<int>().g);
  final C<List<int>> d = D<int, String>();
  t('override', d.m);
  t('super', (d as D).sup);
  t('type parameters', D<int, String>().fn<int>());
  t('mixin', A2().mm);
  t('forwarded', A2.named);

  outer<int>(1);
  in$name(1);
  final int Function(int) i = id;
  t('instantiated', i);
  t('anonymous', (int a, {int? c, required int b}) => 1);
  await Future.value(1).then((v) => t('in a callback', (int a) => 1));
  t('call', ((int a) => a).call);
  t('SDK', 'a'.substring);
  t('SDK, static', int.parse);

  // Too many, by name, and with type arguments.
  final dynamic f = (int a, {int? b}) => a;
  for (final Object? Function() call in [
    () => f(1, 2),
    () => f(1, z: null),
    () => f<int>(1),
    () => Function.apply(f, [], {#b: 3}),
    () => Function.apply(f, [1], {#onlyHere: 3, #b: 4, #a: 5, #Z: 6}),
  ]) {
    t('call', call);
  }
  t('a type', int);
}
