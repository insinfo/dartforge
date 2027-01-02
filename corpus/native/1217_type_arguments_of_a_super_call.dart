// A call of a generic method through `super` passes its type arguments, written or
// inferred.
import 'dart:collection';

class A {
  final List<Object?> log = [];

  String show<T>(T x) => '$T $x';

  String bound<T extends num>([T? x]) => '$T $x';

  Map<K, V> pair<K, V>(K k, {required V v}) => {k: v};

  List<T> listOf<T>(int n, T Function(int) make) => [for (int i = 0; i < n; i++) make(i)];

  String Function<T>(T) get shower => show;

  Iterable<Type> types<T>() sync* {
    yield T;
  }

  Future<Type> later<T>() async => T;

  // Not generic: nothing changes.
  A operator +(int x) {
    log.add(x);
    return this;
  }

  set item(int x) => log.add('item $x');

  int get size => log.length;
}

class B extends A {
  @override
  String show<T>(T x) => 'B ${super.show<T>(x)}';

  @override
  String bound<T extends num>([T? x]) => 'B ${super.bound<T>(x)} ${super.bound()} ${super.bound<int>()}';

  @override
  Map<K, V> pair<K, V>(K k, {required V v}) => super.pair(k, v: v);

  List<String> inferred() {
    final List<Object> objects = super.listOf(1, (i) => i);
    final numbers = super.listOf(1, (i) => i);
    return ['${objects is List<int>}', '${numbers is List<int>}', super.show(1), super.show<num>(1)];
  }

  List<Object?> tearOffs() {
    final String Function(int) instantiated = super.show;
    final explicit = super.show<double>;
    final generic = super.show;
    return [instantiated(1), explicit(1.5), generic<bool>(true), generic is String Function<T>(T)];
  }

  List<Object?> inClosure<T>(T x) => [for (final f in [() => super.show<T>(x), () => super.show<List<T>>([x])]) f()];

  String throughGetter() => super.shower<num>(2);

  Iterable<Object?> generated<T>() sync* {
    yield* super.types<T>();
    yield* super.types<List<T>>();
  }

  Future<List<Object?>> awaited<T>() async => [await super.later<T>(), await super.later<Map<T, int>>()];

  void controls() {
    super + 1;
    super.item = 2;
    print([super.size, log]);
  }
}

class Box<E> extends A {
  String own(E x) => super.show<E>(x);

  String both<T>(T x) => super.show<Map<E, T>>({});
}

mixin M on A {
  @override
  String show<T>(T x) => 'M ${super.show<T>(x)}';

  String other<T>(T x) => super.show<Set<T>>({x});

  List<Object?> torn<T>(T x) => [(super.show<T>)(x), (super.show)(x)];
}

class OnA extends A with M {}

class OnB extends B with M {}

class Twice extends OnB with M {}

class Numbers extends ListBase<int> {
  final List<int> inner = [1, 2];

  @override
  int get length => inner.length;

  @override
  set length(int n) => inner.length = n;

  @override
  int operator [](int i) => inner[i];

  @override
  void operator []=(int i, int v) => inner[i] = v;

  @override
  Iterable<T> map<T>(T Function(int) f) => super.map<T>(f);

  @override
  List<R> cast<R>() => super.cast<R>();

  @override
  T fold<T>(T first, T Function(T, int) f) => super.fold(first, f);
}

// A bound that is the parameter of the class.
class Within<X> {
  bool accepts<T extends X>(Object? x) => x is T;

  Type named<T extends X>() => T;

  Type call<T>(T x) => T;
}

class Anything<Y> extends Within<Object?> {
  List<Object> here() => [super.accepts<dynamic>(null), super.accepts<Object?>(null), super.named<dynamic>(), super.named()];

  List<Object> there(Within<Object?> w) => [w.accepts<dynamic>(null), w.named<dynamic>(), w.named<Object?>(), w.named()];

  Iterable<Type> called() sync* {
    yield super(1);
    yield super<num>(1);
  }
}

Future<void> main() async {
  final b = B();
  print(b.show<num>(1));
  print(b.show('a'));
  print((b as dynamic).show(1));
  print(b.bound<double>(1.5));
  print(b.bound());
  print(b.pair('a', v: 1) is Map<String, int>);
  print(b.pair<Object, num>('a', v: 1) is Map<String, int>);
  print(b.inferred());
  print(b.tearOffs());
  print(b.inClosure<num>(3));
  print(b.throughGetter());
  print(b.generated<String>().toList());
  print(await b.awaited<String>());
  b.controls();
  print(Box<int>().own(1));
  print(Box<int>().both('a'));
  for (final A a in [OnA(), OnB(), Twice()]) {
    print(a.show<num>(4));
    print((a as M).other<num>(4));
    print((a as M).torn<num>(4));
  }
  final n = Numbers();
  print(n.map<String>((x) => '$x') is Iterable<String>);
  print(n.map((x) => x) is Iterable<String>);
  print(n.cast<num>() is List<num>);
  print(n.cast<num>() is List<int>);
  print(n.fold<num>(0.5, (a, x) => a + x));
  final any = Anything<int>();
  print([any.here(), any.there(any), any.there(Within<Object?>()), any.called().toList()]);
}
