// @dart = 2.19
// Before 3.0, `Function` as a supertype means nothing: the class is not a `Function`.
// With a `call` method, an instance still converts to a function where one is expected.
class Implements implements Function {
  int call(int b) => b;
}

class Extends extends Function {
  int call(int b) => b;
}

class With with Function {}

class Several implements Comparable<Several>, Function {
  int compareTo(Several other) => 0;
}

abstract class Base implements Function {}

class Through implements Base {}

mixin Mixin implements Function {}

class Mixed with Mixin {}

mixin OnFunction on Function {
  int get one => 1;
}

class Applied extends Function with OnFunction {}

class Alias = Object with Function;

typedef F = Function;

class ThroughTypedef implements F {}

enum Values implements Function { a }

class Callable implements Function {
  int call() => 3;
}

void test<T>(String name, T value) {
  Object o = value as Object;
  print('$name ${o is Function} ${<T>[] is List<Function>}');
  try {
    print(o as Function);
  } on TypeError {
    print('TypeError');
  }
}

void main() {
  test('implements', Implements());
  test('extends', Extends());
  test('with', With());
  test('several', Several());
  test('through', Through());
  test('mixed', Mixed());
  test('applied', Applied());
  test('alias', Alias());
  test('typedef', ThroughTypedef());
  test('enum', Values.a);
  print(Applied().one);
  print(<Several>[] is List<Comparable<Object?>>);
  Function f = Callable();
  print(f());
  print(f is Callable);
  dynamic d = Callable();
  try {
    Function g = d;
    print(g());
  } on TypeError {
    print('TypeError');
  }
  print(d());
  print(Implements()(4));
}
