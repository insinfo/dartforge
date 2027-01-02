// ddc-wrong: dartdevc 3.6.2 and 3.14.5 give a method taken with `super` the type that the class of the object has for it (UP224), and with 3.14.5 `super.toString == toString` is true in a class with its own `toString` (UP248); the VM and dart2js are right.
// `o.m` is the function of the member that the class of the object has, whoever asks for
// it: a type, `dynamic`, `this` or `super`. A call of it with the wrong arguments throws,
// and does not go to the `noSuchMethod` of the object. N339, N365.

enum Color {
  red;

  dynamic get above => super.toString;
  bool get same => super.toString == toString;
}

enum Loud {
  one;

  @override
  String toString() => 'loud';
  dynamic get above => super.toString;
  bool get same => super.toString == toString;
}

abstract class Named {
  String name(int a);
}

class Silent implements Named {
  @override
  dynamic noSuchMethod(Invocation i) => 'silent ${i.positionalArguments}';
}

class SilentBelow extends Silent {
  bool get same => super.name == name;
}

abstract class Wider {
  String name(num a);
}

class SilentWider extends Silent implements Wider {
  bool get same => super.name == name;
  dynamic get above => super.name;
}

class Base {
  String any(Object? x) => 'any $x';
  String one(int x) => 'one $x';
  String other(int x, [int y = 2]) => 'other $x $y';
}

abstract class Checked {
  String any(covariant Object? x);
  String one(covariant num x);
}

class Child extends Base implements Checked {
  List<bool> get same => [super.any == any, super.one == one, super.other == other];
  dynamic get above => super.one;
}

class GrandChild extends Child {
  List<bool> get below => [super.any == any, super.one == one, super.other == other];
}

mixin Loop on Base {
  @override
  String one(int x) => 'loop ${super.one(x)}';
  Object get inside => one;
}

class Once extends Base with Loop {
  dynamic get first => super.one;
}

class Twice extends Once with Loop {
  dynamic get second => super.one;
  List<bool> get same => [super.one == one, second == first, inside == one];
}

/// The type parameter of the interface makes the parameter covariant.
abstract class Into<T> {
  String one(T x);
}

class IntoInt extends Base implements Into<int> {
  bool get same => super.one == one;
}

class IntoIntBelow extends IntoInt {
  bool get below => super.one == one;
}

void show(Object? Function() body) {
  try {
    print(body());
  } on NoSuchMethodError {
    print('NoSuchMethodError');
  } on TypeError {
    print('TypeError');
  }
}

void main() {
  for (final dynamic x in [Color.red, int, (1, 2), (a: 1, b: 2), StackTrace.current]) {
    final Object o = x;
    final dynamic f = x.toString;
    final dynamic g = o.toString;
    print([f == g, f.hashCode == g.hashCode, f is String Function(), f() == x.toString()]);
    show(() => x.toString(1));
    show(() => f(1));
    show(() => g(a: 1));
  }
  print([Color.red.above(), Color.red.same, Color.red.above == Color.red.toString]);
  print([Loud.one.above(), Loud.one.same, Loud.one.toString()]);

  final silent = Silent();
  final Named named = silent;
  final dynamic free = silent;
  print([named.name == free.name, free.name is String Function(int)]);
  show(() => free.name(1, 2));
  show(() => free.name(1));
  for (final dynamic f in [named.name, free.name]) {
    show(() => f(1));
    show(() => f());
    show(() => f(1, 2));
    show(() => f(1, b: 2));
    show(() => f('text'));
  }
  final wider = SilentWider();
  print([SilentBelow().same, wider.same, wider.above is String Function(num)]);
  print((wider.name as dynamic) is String Function(num));

  final child = Child();
  final Base base = child;
  final Checked checked = child;
  final dynamic above = child.above;
  final dynamic own = base.one;
  print([child.same, GrandChild().same, GrandChild().below]);
  print([base.one == checked.one, base.one == (child as dynamic).one, base.any == checked.any]);
  print([above is String Function(Object?), own is String Function(Object?), above(1), own(2)]);
  show(() => above('text'));
  show(() => own('text'));
  print([(base.other as dynamic)(1), Function.apply(base.other, [1, 3])]);

  final Base into = IntoInt();
  print([IntoInt().same, IntoIntBelow().same, IntoIntBelow().below]);
  print([into.one == (into as dynamic).one, (into.one as dynamic) is String Function(Object?)]);

  final twice = Twice();
  print([twice.same, twice.first(1), twice.second(1), twice.one(1)]);
  final List<num> numbers = <int>[1];
  final Iterable<num> all = numbers;
  print([numbers.add == (numbers as dynamic).add, all.contains == numbers.contains]);
  print([all.contains(1), (numbers.add as dynamic) is void Function(Object?)]);
}
