// The default values that only the generated members of a class pass on.
int passed(int? x) => x == null ? 0 : 1;
int passedByTheMixin() => 1;
int passedByTheEnum() => 1;
int passedByTheSuperclass() => 1;
int passedByTheMostSpecific() => 1;
int neverPassed() => 1;
int passedOver() => 1;
int neverCalled() => 1;
int alwaysNull(int? y) => y == null ? 0 : 1;

class Value {
  final int Function(int?) f;
  const Value(this.f);
}

abstract class Api {
  int call1([Value v = const Value(passed)]);

  /// Nobody calls it.
  int call6([int Function() f = neverCalled]);
}

abstract class Above {
  int call2([int Function() f = passedByTheSuperclass]);
}

mixin M {
  int call3([int Function() f = passedByTheMixin]);
}

abstract class Other {
  int call4([int Function() f = passedByTheEnum]);
}

/// A class that implements everything has no generated member.
abstract class Complete {
  int call5([int Function() f = neverPassed]);
}

class Full implements Complete {
  @override
  int call5([int Function()? f]) => 5;
}

class Answers extends Above with M implements Api {
  @override
  dynamic noSuchMethod(Invocation i) => 1;
}

abstract class First {
  num call7([int Function() f = passedOver]);
}

abstract class Second {
  int call7([int Function() f = passedByTheMostSpecific]);
}

/// Of two declarations, the forwarder has the most specific one.
class Both implements First, Second {
  @override
  dynamic noSuchMethod(Invocation i) => 7;
}

enum E implements Other {
  e;

  @override
  dynamic noSuchMethod(Invocation i) => 2;
}

void main() {
  print([passed(null), alwaysNull(null)]);
  final a = Answers();
  print([a.call1(), a.call2(), a.call3()]);
  print([E.e.call4(), Full().call5(), Both().call7()]);
}
