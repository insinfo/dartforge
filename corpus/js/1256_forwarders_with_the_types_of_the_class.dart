// A method that `noSuchMethod` answers checks its type arguments, its parameters and its
// result with the declaration as the class sees it: after the substitution of the type
// parameters of the interface.
abstract class Bounded<E> {
  T f<T extends E>(T value);
}

class OfNum implements Bounded<num> {
  @override
  dynamic noSuchMethod(Invocation i) {
    print('entered ${i.typeArguments}');
    return 'wrong';
  }
}

abstract class Contravariant<E> {
  void f<U extends E, T extends void Function(U)>();
}

class Functions implements Contravariant<num> {
  @override
  dynamic noSuchMethod(Invocation i) {
    print(i.typeArguments);
    return null;
  }
}

// The declaration of the superclass and the one of the interface agree after the
// substitution.
class Parent<T> {
  T f([String x]);

  @override
  dynamic noSuchMethod(Invocation i) {
    print(i.positionalArguments);
    return 1;
  }
}

abstract class Checked {
  int f([covariant String x]);
}

class Child extends Parent<int> implements Checked {}

abstract class Plain<T> {
  String g([T x]);
}

abstract class CheckedText {
  String g([covariant String x]);
}

class ParentText implements Plain<String> {
  @override
  dynamic noSuchMethod(Invocation i) => '${i.positionalArguments}';
}

class ChildText extends ParentText implements CheckedText {}

// A parameter of a generic function type, and one of `Never`.
abstract class TakesGeneric {
  void f(void Function<T>(List<T>) callback);
}

abstract class TakesNever {
  void f(Never callback);
}

class Both implements TakesGeneric, TakesNever {
  @override
  dynamic noSuchMethod(Invocation i) {
    print('entered');
    return null;
  }
}

abstract class Gives<E> {
  T m<T extends E>();
}

class GivesText implements Gives<num> {
  @override
  dynamic noSuchMethod(Invocation i) => 'x';
}

abstract class Pair<E> {
  Object? m<T extends E, S extends List<T>>(T x, S y);
}

abstract class PairOfNum {
  Object? m<A extends num, B extends List<A>>(A x, B y);
}

class Pairs implements Pair<num>, PairOfNum {
  @override
  dynamic noSuchMethod(Invocation i) => i.typeArguments;
}

void tried(String name, Object? Function() body) {
  try {
    print('$name ${body()}');
  } on TypeError {
    print('$name rejected');
  }
}

void main() {
  final dynamic m = OfNum();
  tried('argument', () => m.f<int>('bad'));
  tried('result', () => m.f<int>(1));
  tried('static', () => OfNum().f<int>(1));
  tried('default', () => m.f(1));
  final dynamic n = Functions();
  tried('contravariant', () => n.f());
  final dynamic c = Child();
  tried('omitted', () => c.f());
  tried('null', () => c.f(null));
  final dynamic g = ChildText();
  tried('omitted', () => g.g());
  tried('null', () => g.g(null));
  final dynamic both = Both();
  tried('generic', () => both.f(42));
  final Gives<num> gives = GivesText();
  tried('inferred', () {
    final int v = gives.m<int>();
    return v + 1;
  });
  final dynamic p = Pairs();
  tried('pair', () => p.m(1, <num>[]));
  tried('pair', () => p.m<int, List<int>>('a', <int>[]));
  tried('pair', () => p.m<int, List<int>>(1, <num>[]));
  tried('pair', () => p.m<int, List<num>>(1, <num>[]));
  tried('pair', () => p.m<int, List<int>>(1, <int>[]));
}
