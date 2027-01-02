// A member that a superclass only forwards to `noSuchMethod`, reached by `super`:
// the superclass has a method that forwards it, with its parameters, its default
// values and its result type, and `super` calls that method.

String show(Invocation i) {
  final kind = i.isGetter ? 'get' : i.isSetter ? 'set' : 'call';
  final names = [
    for (final e in i.namedArguments.entries) '${e.key == #a ? 'a' : 'b'}: ${e.value}',
  ];
  return '$kind ${i.typeArguments} ${i.positionalArguments} $names';
}

class Base {
  String none([String x]);
  String filled(int a, [int b = 3]);
  String named(int x, {int a = 1, int b = 2});
  String bounded<T extends num>([T? x]);
  dynamic get read;
  set written(int x);
  dynamic operator +(int x);
  dynamic operator -();
  dynamic operator [](int i);
  void operator []=(int i, String v);

  @override
  dynamic noSuchMethod(Invocation i) {
    final text = show(i);
    if (i.isSetter || i.memberName == #[]=) {
      print(text);
      return null;
    }
    return i.isGetter ? (int x) => '$text, then $x' : text;
  }
}

class Derived extends Base {
  @override
  String none([String? x = 'own']) => 'derived $x';

  void test() {
    print(super.none());
    print(super.filled(1));
    print(super.named(0, b: 5));
    print(super.named(0));
    print(super.bounded<int>(1));
    print(super.bounded());
    print(super.read(4));
    super.written = 7;
    print(super + 1);
    print(-super);
    print(super[2]);
    super[3] = 'v';
  }

  void detached() {
    final f = super.none;
    print(f());
    print(f('given'));
    print(none());
    final g = super.named;
    print(g(1, a: 9));
    final h = super.bounded;
    print(h<int>(2));
    print(h());
    print(super.none == super.none);
  }
}

/// No class has another one.
class Same extends Base {
  void test() {
    print(super.none is String Function([String?]));
    print(super.bounded is String Function<T extends num>([T?]));
  }

  Iterable<Object?> walk() sync* {
    yield super.filled(2);
    yield* [1, 2].map((x) => super.filled(x, 0));
  }
}

/// `super` in a compound assignment and as a function.
class Counter {
  int get count;
  set count(int v);
  String operator [](int i);
  void operator []=(int i, Object? v);
  String call([String x = 'omitted']);

  @override
  dynamic noSuchMethod(Invocation i) {
    print(show(i));
    return i.isGetter ? 1 : 'r';
  }
}

class Counts extends Counter {
  void test() {
    super.count += 2;
    print(super.count++);
    super[1] += 'x';
    print(super());
    print(super('given'));
  }
}

/// The result is checked against the type of the member.
class Wrong {
  int count();
  int get size;

  @override
  dynamic noSuchMethod(Invocation i) => 'text';
}

class Asks extends Wrong {
  void test() {
    for (final body in [() => super.count(), () => super.size]) {
      try {
        print(body());
      } on TypeError {
        print('TypeError');
      }
    }
  }
}

/// `super` of a mixin: the superclass is that of each application.
abstract class Shape {
  String area(Object by, [int scale]);
}

mixin Measured on Shape {
  String measure(Object by) => super.area(by);
}

class Square implements Shape {
  @override
  String area(covariant String by, [int scale = 4]);

  @override
  dynamic noSuchMethod(Invocation i) => 'square ${i.positionalArguments}';
}

class Circle implements Shape {
  @override
  String area(Object by, [int? scale]);

  @override
  dynamic noSuchMethod(Invocation i) => 'circle ${i.positionalArguments}';
}

class Plane implements Shape {
  @override
  String area(Object by, [int scale = 1]) => 'plane $by $scale';
}

class MeasuredSquare = Square with Measured;
class MeasuredCircle = Circle with Measured;
class MeasuredPlane = Plane with Measured;

void main() {
  Derived()
    ..test()
    ..detached();
  final same = Same()..test();
  print(same.walk().toList());
  Counts().test();
  Asks().test();
  for (final m in <Measured>[MeasuredSquare(), MeasuredCircle(), MeasuredPlane()]) {
    for (final by in <Object>['side', 2]) {
      try {
        print(m.measure(by));
      } on TypeError {
        print('TypeError');
      }
    }
  }
}
