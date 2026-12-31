// A dynamic call of a function value that passes a number of type arguments the
// function does not take throws `NoSuchMethodError`; passing none is allowed.
import 'dart:async';

class A {
  dynamic local(x) {
    inner() => 'called';
    return inner;
  }

  T generic<T>(T x) => x;
  int plain(int x) => x;
  int call(int x) => x;
}

class B extends A {
  @override
  T generic<T>(T x) => x;
  @override
  int plain(int x, [int y = 0]) => x + y;
}

class Box<T> {
  final T value;
  Box(this.value);
  Box.two(this.value, Object? other);
}

class Simple {
  Simple();
}

extension type Id(int id) {
  Id.next(int id) : this(id + 1);
}

extension type Wrap<T>(T value) {}

extension E on int {
  int twice(int x) => this * 2 + x;
  String kind<T>(T x) => '$T $x';
}

extension G<S> on List<S> {
  String both<T>(T x) => '$S $T $x';
}

G top<G>(G g) => g;
Type typeOf<T>() => T;
int one() => 1;
int named({int a = 1, required int b}) => a + b;
Future<int> later(int x) async => x;
Iterable<int> several(int x) sync* {
  yield x;
}

void t(String name, Object? Function() f) {
  try {
    print('$name ${f()}');
  } on NoSuchMethodError {
    print('$name NoSuchMethodError');
  } on TypeError {
    print('$name TypeError');
  }
}

void main() {
  dynamic x = A().local(1), a = A(), c = () => 1, g = top, o = one;
  dynamic l = <T>(T a) => a, w = <T, S>() => '$T $S', n = named;
  t('local', () => x<List>());
  t('local, none', () => x());
  t('literal', () => c<int>());
  t('static', () => o<int>());
  t('static, none', () => o());
  t('named', () => n<int>(b: 2));
  t('named, none', () => n(b: 2));
  t('generic', () => g<int>(1));
  t('generic, none', () => g(1));
  t('generic, two', () => g<int, int>(1));
  t('generic literal', () => l<int>(1));
  t('generic literal, two', () => l<int, int>(1));
  t('two parameters, one', () => w<int>());
  t('two parameters', () => w<int, String>());
  t('two parameters, none', () => w());
  t('method', () => a.generic<int>(2));
  t('method, two', () => a.generic<int, int>(2));
  t('plain method', () => a.plain<int>(2));
  t('callable object', () => a<int>(3));
  t('callable object, none', () => a(3));
  for (final A k in [A(), B()]) {
    dynamic p = k.plain, q = k.generic;
    t('tear-off', () => p<int>(1));
    t('tear-off, none', () => p(1));
    t('generic tear-off', () => q<int>(1));
    t('generic tear-off, two', () => q<int, int>(1));
    t('generic tear-off, none', () => q(1));
  }
  t('null', () => (null as dynamic)());
  t('list', () => ([1] as dynamic).add<int>(1));
  t('list tear-off', () => (([1] as dynamic).add)<int>(1));
  t('list map', () => ([1] as dynamic).map<int, int>((x) => x));
  dynamic box = Box.new,
      two = Box.two,
      simple = Simple.new,
      fixed = Box<int>.new;
  t('constructor', () => box<int>(1).runtimeType);
  t('constructor, none', () => box(1).runtimeType);
  t('constructor, two', () => box<int, int>(1));
  t('named constructor', () => two<num>(1, 2).runtimeType);
  t('named constructor, two', () => two<num, num>(1, 2));
  t('constructor of a class without parameters', () => simple<int>());
  t('constructor of a class without parameters, none',
      () => simple().runtimeType);
  t('instantiated constructor', () => fixed<int>(1));
  t('instantiated constructor, none', () => fixed(1).runtimeType);
  dynamic id = Id.new, next = Id.next, wrap = Wrap.new;
  t('extension type', () => id<int>(1));
  t('extension type, none', () => id(1));
  t('extension type constructor', () => next<int>(1));
  t('extension type constructor, none', () => next(1));
  t('generic extension type', () => wrap<int>(1));
  t('generic extension type, two', () => wrap<int, int>(1));
  dynamic twice = 1.twice, kind = 1.kind, both = <num>[].both;
  t('extension', () => twice<int>(1));
  t('extension, none', () => twice(1));
  t('generic extension member', () => kind<num>(1));
  t('generic extension member, none', () => kind(1));
  t('generic extension member, two', () => kind<num, num>(1));
  t('member of a generic extension', () => both<String>('x'));
  t('member of a generic extension, two', () => both<String, int>('x'));
  final String Function<T>(T) typed = 1.kind;
  t('generic extension member, typed', () => typed<num>(1));
  final int Function(int) instantiated = top;
  t('instantiated', () => (instantiated as dynamic)<int>(1));
  t('instantiated, none', () => (instantiated as dynamic)(1));
  t('async', () => (later as dynamic)<int>(1));
  t('sync*', () => (several as dynamic)<int>(1));
  t('sync*, none', () => (several as dynamic)(1).toList());
  t('only a type', () => (typeOf as dynamic)<List<int>>());
  t('only a type, two', () => (typeOf as dynamic)<int, int>());
  t('apply', () => Function.apply(one, []));
  final completer = Completer<int>();
  dynamic complete = completer.complete;
  t('sdk tear-off', () => complete<int>(1));
  print(completer.isCompleted);
  t('print', () => (print as dynamic)<int>(1));
}
