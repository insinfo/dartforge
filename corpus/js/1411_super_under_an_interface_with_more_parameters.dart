// ddc-wrong: dartdevc 3.6.2 and 3.14.5 give a method taken with `super` the type that the class of the object has for it (UP224); the VM and dart2js are right.
// The word `covariant` of an interface gives the superclass a method with the type of the
// interface, which checks the value, but not where the interface has more parameters than
// the inherited method: `super.m` is then the inherited one, with its own type.

class Box {
  void grow(int v) => print('Box $v');
  void named({int by = 1}) => print('Box by $by');
}

abstract class Wide {
  void grow(covariant Object? v, [int y]);
  void named({covariant Object? by, int and});
}

abstract class Base extends Box implements Wide {}

mixin AddsWide implements Wide {}

abstract class Applied extends Box with AddsWide {}

// The interface has as many parameters as the inherited methods.
abstract class Same {
  void grow(covariant Object? v);
  void named({covariant Object? by});
}

mixin AddsSame implements Same {}

class Inherits extends Box with AddsSame {
  void show() {
    final Object f = super.grow, g = super.named;
    print([f is void Function(Object?), f == grow, g is void Function({Object? by}), g == named]);
  }
}

class Child extends Base {
  @override
  void grow(Object? v, [int y = 0]) => print('Child $v $y');
  @override
  void named({Object? by, int and = 0}) => print('Child $by $and');

  void show() {
    final Object f = super.grow, g = super.named;
    print([f is void Function(int), f is void Function(Object?), f is void Function(int, [int])]);
    print([g is void Function({int by}), g is void Function({Object? by}), g is void Function({int by, int and})]);
    print([f == super.grow, f == grow]);
    super.grow(1);
    super.named(by: 2);
  }
}

class OfMixin extends Applied {
  @override
  void grow(Object? v, [int y = 0]) => print('OfMixin $v $y');
  @override
  void named({Object? by, int and = 0}) => print('OfMixin $by $and');

  void show() {
    final Object f = super.grow, g = super.named;
    print([f is void Function(int), f is void Function(Object?), f is void Function(int, [int])]);
    print([g is void Function({int by}), g is void Function({Object? by}), g is void Function({int by, int and})]);
    super.grow(1);
    super.named(by: 2);
  }
}

// The interface of the superclass has more parameters than that of the mixin.
class Again extends Base with AddsSame {
  @override
  void grow(Object? v, [int y = 0]) {}
  @override
  void named({Object? by, int and = 0}) {}

  void show() {
    final Object f = super.grow, g = super.named;
    print([f is void Function(int), f is void Function(Object?)]);
    print([g is void Function({int by}), g is void Function({Object? by})]);
  }
}

// The same with the bound of a type parameter.
class Bounded {
  void of<X extends int>(List<X> list) => print(list);
}

abstract class Bounds<T> {
  void of<X extends T>(List<X> list, [int more]);
}

abstract class WithBounds extends Bounded implements Bounds<int> {}

class UnderBounds extends WithBounds {
  @override
  void of<X extends int>(List<X> list, [int more = 0]) {}

  void show() {
    print(super.of == super.of);
    final Object f = super.of;
    print([f is void Function<X extends int>(List<X>), f is void Function<X extends int>(List<X>, [int])]);
    super.of<int>([1]);
  }
}

// The function that the class takes from itself, and that a mixin takes with `super`.
abstract class Own extends Box implements Wide {
  Object get own => grow;
  Object get above => super.grow;
}

mixin OnBox on Box {
  Object get mixed => super.grow;
  void again() => super.grow(1);
}

class UnderOwn extends Own with OnBox {
  @override
  void grow(Object? v, [int y = 0]) {}
  @override
  void named({Object? by, int and = 0}) {}
  Object get here => super.grow;
}

class Between extends Box with AddsWide, OnBox {
  @override
  void grow(Object? v, [int y = 0]) {}
  @override
  void named({Object? by, int and = 0}) {}
  Object get here => super.grow;
}

class Before extends Box with OnBox, AddsWide {
  @override
  void grow(Object? v, [int y = 0]) {}
  @override
  void named({Object? by, int and = 0}) {}
  Object get here => super.grow;
}

// The inherited method is the one of a mixin.
mixin Grows {
  void grow(int v) => print('Grows $v');
}

abstract class Grow {
  void grow(covariant Object? v, [int y]);
}

mixin AddsGrow implements Grow {}

abstract class Alias = Object with Grows, AddsGrow;

class UnderAlias extends Alias {
  @override
  void grow(Object? v, [int y = 0]) {}
  Object get here => super.grow;
}

String types(Object f) => '${[
      f is void Function(int),
      f is void Function(Object?),
      f is void Function(int, [int]),
    ]}';

void detached() {
  final u = UnderOwn(), b = Between(), e = Before();
  print([u.own, u.above, u.mixed, u.here].map(types).join(' '));
  print([b.mixed, b.here, e.mixed, e.here].map(types).join(' '));
  print([u.own == u.grow, u.above == u.mixed, u.above == u.here]);
  print([b.mixed == b.here, e.mixed == e.here]);
  for (final OnBox o in [u, b, e]) {
    o.again();
  }
  print(types(UnderAlias().here));
}

void attempt(void Function() body) {
  try {
    body();
  } on TypeError {
    print('TypeError');
  }
}

void main() {
  Inherits().show();
  Child()
    ..show()
    ..grow('a', 1)
    ..named(by: 'b', and: 2);
  OfMixin()
    ..show()
    ..grow('a', 1)
    ..named(by: 'b', and: 2);
  Again().show();
  UnderBounds().show();
  detached();
  attempt(() => (Inherits() as Same).grow('a'));
  attempt(() => (Inherits() as dynamic).named(by: 'a'));
}
