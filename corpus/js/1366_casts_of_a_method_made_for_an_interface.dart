// ddc-wrong: dartdevc 3.6.2 and 3.14.5 stop at the covariance check of a generic method whose parameter has its type variable (UP221); the VM and dart2js are right.
// The method that a class makes over an inherited one, because its interface adds a reason
// to check a parameter, passes its arguments on with a cast: of each one whose type there
// is not that of the inherited method. At -O3 dart2js drops the checks of the parameters,
// and keeps these casts. JS388.

class Base<T> {
  String one(T a, {num? n}) => 'one $a $n';
  String two(int a, [num? b]) => 'two $a $b';
  String four(covariant int a, int b) => 'four $a $b';
  String five<S extends num>(List<S> a) => 'five ${a.length}';
  bool six(num a) => a == 1;
  String seven(num a) => 'seven $a';
}

abstract class Wider {
  String one(covariant Object a, {num? n});
  String two(covariant num a, [covariant Object? b]);
}

/// The word is new in the second parameter only, and the method casts the first one too.
abstract class Word {
  String four(covariant num a, covariant int b);
}

abstract class WiderList {
  String five<S extends num>(covariant Iterable<S> a);
  bool six(covariant Object a);
}

/// The method of the class is made, and has nothing to cast.
abstract class SameType<T> {
  String seven(covariant T a);
}

class A extends Base<num> implements Wider {}

class B extends Base<num> implements Word {}

class C extends Base<num> implements WiderList {}

class D extends Base<num> implements SameType<num> {
  bool get same => super.seven == seven;
}

class E<T extends num> extends Base<T> implements Wider {}

mixin Own {
  String one(num a) => 'own $a';
}

abstract class WiderOwn {
  String one(covariant Object a);
}

class F extends Object with Own implements WiderOwn {}

class G extends F {}

/// Only the parameters that are covariant take any value in the type of the function.
class Generic {
  String takes(void Function<T>() g, num a) => 'takes $a';
  String typed<S>(S a) => 'typed $a';
}

abstract class WiderGeneric {
  String takes(void Function<T>() g, covariant Object a);
  String typed<S>(covariant Object? a);
}

class H extends Generic implements WiderGeneric {}

class P {}

class Q extends P {}

class Of<T> {
  void both(T x, num y) {}
}

abstract class Words {
  void both(covariant Q x, covariant num y);
}

class I extends Of<Q> implements Words {}

void step(String name, Object? Function() body) {
  try {
    print('$name: ${body()}');
  } on TypeError {
    print('$name: error');
  }
}

void main() {
  for (final Wider a in [A(), E<num>(), E<int>()]) {
    step('one', () => a.one('x'));
    step('one of a number', () => a.one(1, n: 2));
    step('two', () => a.two(1.5));
    step('two, second', () => a.two(1, 'x'));
    step('two of numbers', () => a.two(1, 2.5));
  }
  step('one of a narrower class', () => (E<int>() as Wider).one(1.5));
  final Word b = B();
  step('four', () => b.four(1.5, 1));
  step('four of integers', () => b.four(1, 1));
  final WiderList c = C();
  step('five of a set', () => c.five<int>({1}));
  step('five of another list', () => c.five<int>(<num>[1]
      .where((n) => n is int).map((n) => n as int)));
  step('five of a list', () => c.five<num>(<int>[1]));
  step('six', () => c.six('x'));
  step('six of a number', () => c.six(1));
  step('seven', () => D().seven(1));
  step('same', () => D().same);
  final WiderGeneric h = H();
  step('typed', () => h.typed<int>('x'));
  step('typed of an integer', () => h.typed<int>(1));
  print([
    h.takes is void Function(Object, Object),
    h.takes is void Function(void Function<T>(), Object),
    I().both is void Function(P, num),
  ]);
  for (final WiderOwn f in [F(), G()]) {
    step('own', () => f.one('x'));
    step('own of a number', () => f.one(1));
  }
}
