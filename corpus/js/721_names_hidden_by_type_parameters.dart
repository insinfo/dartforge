// prod-follows-dart2js: the class of a list is `JSArray` in its text.
// A type parameter hides every declaration around it with its name: read as a
// value, written as a type, in a test, a cast, a pattern and a `catch` (N193).
class T<A> {}

class U {}

typedef V<X extends num> = Map<X, X>;
int W = 7;
int get Z => 8;
void Y() {}

enum K { a }

String show<A>(A? a) => '$A';

extension Ex<T, V> on Map<T, V> {
  Type get t => T;
  List<Object> get all =>
      [T, V, <T>[].runtimeType, <V, T>{} is Map<int, String>];
  bool has(Object? o) => o is V;
  Type Function() get later => () => T;
  static Type st<W>() => W;
}

mixin Mx<T, W> {
  Type get mt => T;
  Type get mw => W;
  late final Type lazy = W;
  Object cast(Object? o) {
    try {
      return o as W ?? 'null';
    } on TypeError {
      return 'no';
    }
  }
}

class Mc = Object with Mx<int, String>;

enum En<U, Z> {
  one<int, String>(),
  two<bool, double>();

  const En();
  Type get u => U;
  Type get z => Z;
  List<U> get empty => <U>[];
  String text() => '$U $Z';
}

extension type Et<U, Y>(Object? o) {
  Type get u => U;
  Type get y => Y;
  bool get isU => o is U;
  Et<Y, U> swap() => Et<Y, U>(o);
  static Type s<V>() => V;
}

typedef G<T, V> = Map<T, List<V>>;
typedef H<W> = W Function<U>(W, U);
typedef R<U> = ({U a, T<U> b});

abstract class Base {
  int get P => 1;
  Object Q() => 'method Q';
  static int S = 3;
}

class Sub<P, Q, S> extends Base {
  Type get p => P;
  List<Object> get two => [Q, S];
  Object fromSuper() => [super.P, super.Q(), this.P, this.Q()];
  Type m<P>() => P;
  Type Function<S>() get gen => <S>() => S;
}

class Members {
  int X = 5;
  String M() => 'member';
  static int N = 6;
  Type x<X>() => X;
  List<Object> mix<M, N>(M a, N b) => [M, N, a is M, b is N, '$M', X];
  Object plain() => [X, M(), N];
  void set<X>(X v) => print([X, v, this.X]);
}

class Fields<T, W> {
  final Type a = T;
  static int w = 7;
  final Type b;
  final Object c;
  Fields()
      : b = W,
        c = [T, W] {
    print([T, W, a, b, c]);
  }
  factory Fields.named() {
    print([T, W]);
    return Fields<T, W>();
  }
  T? value;
  Type get viaDefault => _d();
  Type _d<Z extends T>() => Z;
  Iterable<Type> gen() sync* {
    yield T;
    yield* [W, T];
  }

  Stream<Type> stream() async* {
    yield W;
  }

  Future<List<Type>> later() async {
    await null;
    final f = () async => T;
    return [await f(), W];
  }
}

Type top<W>([Object? o]) => W;
List<Object> many<U, V, Z, Y>(U u, V v) {
  Type local<U>() => U;
  List<Object> deep<V>() {
    Type inner<Z>() => Z;
    return [U, V, inner<V>(), () => V is Type, Y];
  }

  final W = 'local variable';
  final r = switch (u as Object?) {
    U x when U == int => 'int $x',
    V() => 'V',
    _ => 'other',
  };
  try {
    throw v as Object;
  } on V catch (e) {
    print('caught $e as $V');
  }
  for (final U in [1]) {
    print(U);
  }
  return [
    U,
    V,
    Z,
    Y,
    local<bool>(),
    deep<num>().take(3).toList(),
    W,
    r,
    U == V
  ];
}

List<Object?> tests<U, T>(Object? o) => [
      o is U,
      o is! U,
      o is T?,
      o is List<U>,
      switch (o) {
        U() => 'U',
        T(:final hashCode) when hashCode == o.hashCode => 'T',
        _ => 'none',
      },
      switch (o) {
        final U u => 'U $u',
        [final U u] => 'list of $u',
        _ => 'none',
      },
      (() {
        try {
          return o as U;
        } on TypeError {
          return 'no cast';
        }
      })(),
      (() {
        try {
          throw o!;
        } on U catch (e) {
          return 'U: $e';
        } on T {
          return 'T';
        } catch (e) {
          return 'other';
        }
      })(),
    ];

class Tests<U, int> {
  List<bool> of(Object? o) => [o is U, o is int, o is List<int>, o is U?];
  Object cast(Object o) {
    try {
      return o as int ?? '';
    } on TypeError {
      return 'no';
    }
  }

  bool plain(num n) => n is int;
}

mixin TestsM<U> {
  List<bool> ofM(Object? o) => [o is U, o is List<U>];
}

class TestsC extends Tests<String, bool> with TestsM<Duration> {}

extension TestsX<U> on List<U> {
  List<bool> ofX(Object? o) => [o is U, o is List<U>];
}

bool same<T, U>() => T == U;
bool sameHash<T>() => T.hashCode == (int).hashCode && identical(T, int);
String texts<T>() => T.toString() + '$T' + (T).toString();
Map<Type, int> keys<T, W>() => {T: 1, W: 2};
Object records<T, W>() => (T, w: W);
Object pass<T>() => show<T>(null) + [T].toString();
Object cascade<T>() => [T]..add(T);
Object cond<T>(bool b) => b ? T : W;
Object nulls<T>(Object? o) => o ?? T;
void param<T>({Type? a}) => print([a ?? T]);
R<int> rec() => (a: 1, b: T<int>());

void main() async {
  final m = <String, int>{};
  print([m.t, m.all, m.has(1), m.has('a'), m.later(), Ex.st<bool>()]);
  final c = Mc();
  print([c.mt, c.mw, c.lazy, c.cast(1), c.cast('s')]);
  for (final e in En.values) {
    print([e.u, e.z, e.empty.runtimeType, e.text()]);
  }
  final e = Et<int, String>(3);
  print([e.u, e.y, e.isU, e.swap().u, e.swap().isU, Et.s<double>()]);
  print(
      [G<int, bool>, <G<int, bool>>[].runtimeType, rec().a, rec().b is T<int>]);
  final s = Sub<int, bool, String>();
  print([s.p, s.two, s.m<double>(), s.gen<num>()]);
  final x = Members();
  print([x.x<int>(), x.mix<int, String>(1, 'a'), x.plain()]);
  x.set<num>(2);
  final f = Fields<int, String>.named();
  print([
    Fields.w,
    f.viaDefault,
    f.gen().toList(),
    await f.stream().toList(),
    await f.later()
  ]);
  print([top<int>(), many<int, String, bool, double>(1, 'v')]);
  print([
    same<int, int>(),
    same<int, U>(),
    sameHash<int>(),
    texts<bool>(),
    keys<int, U>()
  ]);
  print([
    records<int, U>(),
    pass<bool>(),
    cascade<int>(),
    cond<num>(true),
    cond<num>(false),
    nulls<int>(null)
  ]);
  param<int>();
  final Type Function() tear = top<String>;
  print([tear(), W, Z, U, K.a]);
  Y();
  for (final o in <Object>[
    1,
    'a',
    true,
    U(),
    T<int>(),
    [2],
    ['b']
  ]) {
    print([
      o is String ? o : o.runtimeType,
      tests<int, String>(o),
      TestsC().of(o)
    ]);
    print([TestsC().ofM(o), <String>[].ofX(o), TestsC().cast(o)]);
  }
  print([TestsC().plain(1), Tests<int, num>().plain(1), TestsC().ofM(Duration.zero)]);
}
