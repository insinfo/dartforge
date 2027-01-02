// A method that passes the call to `noSuchMethod`, where interfaces declare it with
// types that are subtypes of each other: the names and the default values are those of
// the first declaration, the types are the combined ones, and the one of a superclass
// stays when the first declaration has its type.
mixin Shown {
  @override
  dynamic noSuchMethod(Invocation i) => '${i.positionalArguments}';
}

mixin Types {
  @override
  dynamic noSuchMethod(Invocation i) => i.typeArguments.single;
}

mixin Wrong {
  @override
  dynamic noSuchMethod(Invocation i) => 42;
}

abstract class AnyText {
  dynamic f([String x]);
}

abstract class ObjectText {
  Object? f([covariant String x]);
}

abstract class PlainObjectText {
  Object? f([String x = 'plain']);
}

// The method of the superclass stays: the first declaration is the one it was made of.
class Parent with Shown implements AnyText {}

class Child extends Parent implements ObjectText {}

// The other order, where the superclass's method is made of the covariant one.
class CheckedParent with Shown implements ObjectText {}

class PlainChild extends CheckedParent implements AnyText {}

class AnyObject with Shown implements AnyText, PlainObjectText {}

class ObjectAny with Shown implements PlainObjectText, AnyText {}

// The bounds of a type parameter are combined.
abstract class AnyBound {
  Type g<T extends List<dynamic>>();
}

abstract class ObjectBound {
  Type g<T extends List<Object?>>();
}

class AnyObjectBound with Types implements AnyBound, ObjectBound {}

class ObjectAnyBound with Types implements ObjectBound, AnyBound {}

// The bound of the first declaration uses the type parameter of its class.
abstract class OfClass<E> {
  Type g<T extends E>();
}

abstract class OfInt {
  Type g<T extends int>();
}

class ClassInt with Types implements OfClass<int>, OfInt {}

class IntClass with Types implements OfInt, OfClass<int> {}

class Generic<K> with Types implements OfClass<Map<K, int>> {}

// A covariant parameter of the type of a type parameter with another name and bound.
abstract class TakesOfClass<E> {
  dynamic take<T extends E>(covariant T x, {covariant List<T>? rest});
}

abstract class TakesNumber {
  Object? take<U extends num>(covariant U x, {covariant List<U>? rest});
}

class TakesClassNumber with Wrong implements TakesOfClass<num>, TakesNumber {}

class TakesNumberClass with Wrong implements TakesNumber, TakesOfClass<num> {}

// The result and the parameters are checked against the combined type.
abstract class AnyList {
  List<dynamic> read();

  void write(List<dynamic> x);

  set item(List<dynamic> x);
}

abstract class ObjectList {
  List<Object?> read();

  void write(List<Object?> x);

  set item(List<Object?> x);
}

class AnyObjectList with Wrong implements AnyList, ObjectList {}

class ObjectAnyList with Wrong implements ObjectList, AnyList {}

// A mixin that has more than one copy of its method is the first declaration.
class Base {
  int f() => 1;
}

mixin Adds on Base {
  @override
  int f() => super.f() + 1;
}

class Once extends Base with Adds {}

class Twice extends Once with Adds {}

abstract class Number {
  int f();
}

class MixinNumber with Wrong implements Adds, Number {}

class NumberMixin with Wrong implements Number, Adds {}

class OnlyMixin with Wrong implements Adds {}

// Declarations with a body, in the order that is not the one of the program.
class TextA {
  String s([String n = 'a']) => n;
}

class TextB {
  String s([String n = 'b']) => n;
}

class BThenA with Shown implements TextB, TextA {}

class AThenB with Shown implements TextA, TextB {}

// An abstract method of a mixin, over the one of the superclass.
abstract class OfSuper {
  String s([String x = 'super']);
}

mixin OfMixin {
  String s([String x = 'mixin']);
}

class SuperMixin extends OfSuper with OfMixin, Shown {}

void tried(Object? Function() body) {
  try {
    print(body());
  } on TypeError catch (e) {
    print('TypeError ${'$e'.contains('List<Object?>')}');
  }
}

void main() {
  for (final dynamic o in [Parent(), Child(), CheckedParent(), PlainChild(), AnyObject(), ObjectAny()]) {
    tried(() => o.f());
    tried(() => o.f(null));
    tried(() => o.f('x'));
    print(o.f is Object? Function([String?]));
  }
  for (final dynamic o in [AnyObjectBound(), ObjectAnyBound()]) {
    print(o.g() == List<Object?>);
  }
  for (final dynamic o in [ClassInt(), IntClass(), Generic<String>()]) {
    print(o.g());
    print(o.g<Never>());
  }
  for (final dynamic o in [AnyObjectList(), ObjectAnyList()]) {
    tried(() => o.read());
    tried(() => o.write(3));
    tried(() => o.item = 3);
  }
  for (final dynamic o in [TakesClassNumber(), TakesNumberClass()]) {
    tried(() => o.take<int>(1, rest: <int>[2]));
    tried(() => o.take<int>('wrong'));
    tried(() => o.take<int>(1.5));
    tried(() => o.take<int>(1, rest: <num>[2]));
  }
  print(Twice().f());
  for (final dynamic o in [MixinNumber(), NumberMixin(), OnlyMixin()]) {
    final f = o.f;
    print([o.f(), f(), f is int Function(), f == o.f]);
  }
  print([BThenA().s(), AThenB().s(), SuperMixin().s()]);
}
