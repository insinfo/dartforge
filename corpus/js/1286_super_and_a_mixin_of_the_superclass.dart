// `super.m` is the member that the superclass has: where a mixin of the superclass
// replaces one of the class under it, what a `dynamic` argument is converted to comes
// from the mixin.
import 'dart:async';

class Narrow {
  String f(int x) => 'narrow';
  T same<T>(int x, T y) => y;
  num get n => 1;
  set w(int v) => print('narrow $v');
  int operator [](int i) => i;
  void operator []=(int i, int v) => print('narrow $i $v');
  int operator +(int x) => x;
}

mixin Wide on Narrow {
  @override
  String f(Object? x) => 'wide $x';
  @override
  T same<T>(Object? x, T y) => y;
  @override
  int get n => 2;
  @override
  set w(Object? v) => print('wide $v');
  @override
  int operator [](Object? i) => 7;
  @override
  void operator []=(Object? i, Object? v) => print('wide $i $v');
  @override
  int operator +(Object? x) => 9;
}

class Base extends Narrow with Wide {}

class Below extends Base {
  @override
  String f(Object? x) => 'below';

  void each(dynamic x) {
    print([super.f(x), super.same<int>(x, 1), super.n, super[x], super + x]);
    super.w = x;
    super[x] = x;
    super[x] += 1;
    super[x]++;
    super.w = super.n + super.same(x, 1);
    final String Function(Object?) read = super.f;
    print(read(x));
  }

  Iterable<Object> all(dynamic x) sync* {
    yield super.f(x);
    yield super[x];
    yield super + x;
  }
}

abstract class Api {
  String f(Object? x);
}

mixin OnBase on Base implements Api {
  @override
  String f(Object? x) => super.f(x);

  void each(dynamic x) {
    print([super.f(x), super.same<int>(x, 1), super.n, super[x], super + x]);
    super.w = x;
    super[x] = x;
    super[x] += 1;
  }
}

class Applied extends Base with OnBase {}

// The type after `on` whose member takes more.
abstract class FutureApi {
  String g(FutureOr<num> x);
}

class OfInt {
  String g(FutureOr<int> x) => 'int';
}

class OfNum extends OfInt {
  @override
  String g(FutureOr<num> x) => 'num';
}

mixin OnBoth on OfInt, OfNum implements FutureApi {
  String probe(dynamic x) => super.g(x);
}

class Both extends OfNum with OnBoth {}

// A type parameter of the class seen through two levels.
class Holder<T> {
  T kept;
  Holder(this.kept);
  String put(T x) => 'put $x';
}

mixin Puts<T> on Holder<T> {
  @override
  String put(Object? x) => 'any $x';
}

class Strings extends Holder<String> with Puts<String> {
  Strings() : super('a');
}

class More extends Strings {
  String read(dynamic x) => super.put(x) + super.kept;
  void write(dynamic x) => super.kept = x;
}

// No mixin: the setter of an interface, nearer than the one with the body.
class Root {
  set w(Object? v) => print('root $v');
  void operator []=(Object? i, Object? v) => print('root $i $v');
}

class Middle extends Root {}

abstract class Asks {
  set w(int v);
  void operator []=(int i, int v);
}

class Reached extends Middle implements Asks {}

class Writes extends Reached {
  void put(dynamic x) {
    super.w = x;
    super[x] = x;
    super[0] = x;
  }
}

void attempt(void Function() body) {
  try {
    body();
  } on TypeError {
    print('TypeError');
  }
}

void main() {
  for (final Object? x in [1, 'text', null]) {
    attempt(() => Below().each(x));
    attempt(() => print(Below().all(x).toList()));
    attempt(() => Applied().each(x));
    attempt(() => print(Applied().f(x)));
  }
  attempt(() => Writes().put('text'));
  attempt(() => print(Both().probe(1.5)));
  attempt(() => print(Both().probe('x')));
  attempt(() => print(More().read(1)));
  attempt(() => More().write(1));
}
