// `==` where no class below the static type has its own, where one has, and
// where it comes from a mixin, an interface, a proxy of members or a type
// variable; and `runtimeType` of every kind of value, also when a class has its
// own.
class Plain {
  const Plain(this.x);
  final int x;
}

class SubPlain extends Plain {
  SubPlain(super.x);
}

// No class below this one is ever made with an `==`.
abstract class Shape {}

class Square implements Shape {}

class Circle extends Object implements Shape {}

// One implementation, far from the static type, has an `==`.
abstract class Node {}

class Leaf implements Node {}

class Valued implements Node {
  Valued(this.v);
  final int v;
  @override
  bool operator ==(Object other) => other is Valued && other.v == v;
  @override
  int get hashCode => v;
}

mixin ByName {
  String get name;
  @override
  bool operator ==(Object other) => other is ByName && other.name == name;
  @override
  int get hashCode => name.hashCode;
}

abstract class Animal {}

class Dog extends Animal with ByName {
  Dog(this.name);
  @override
  final String name;
}

// The `==` is two classes above, and the one between declares it abstract.
class Base {
  Base(this.k);
  final int k;
  @override
  bool operator ==(Object other) => other is Base && other.k == k;
  @override
  int get hashCode => k;
}

abstract class Middle extends Base {
  Middle(super.k);
  @override
  bool operator ==(Object other);
}

class Low extends Middle {
  Low(super.k);
}

// An interface with an `==` gives no implementation.
class Claims implements Base {
  @override
  final int k = 1;
  // ignore: hash_and_equals
  @override
  int get hashCode => 7;
}

// Everything that it does not have goes to `noSuchMethod`; `==` does not.
class Mock implements Node {
  @override
  dynamic noSuchMethod(Invocation i) => true;
}

class FakeType implements Type {
  const FakeType(this.n);
  final int n;
  @override
  bool operator ==(Object other) => other is FakeType || other == int;
  @override
  int get hashCode => 0;
  @override
  String toString() => 'FakeType';
}

class Typed {
  @override
  Type get runtimeType => const FakeType(1);
}

class Box<T> {
  Box(this.v);
  final T v;
  bool same(T other) => v == other;
  bool sameBox(Box<T> other) => this == other;
}

enum Kind { a, b }

bool shapes(Shape? a, Shape? b) => a == b;
bool plains(Plain a, Plain? b) => a == b;
bool plainAny(Plain? a, Object? b) => a == b;
bool nodes(Node a, Node b) => a == b;
bool animals(Animal? a, Animal? b) => a != b;
bool lists(List<int>? a, List<int>? b) => a == b;
bool types(Type a, Type b) => a == b;
bool anyOf<T extends Shape?>(T a, T b) => a == b;

void main(List<String> args) {
  final square = Square(), none = args.isEmpty ? null : square;
  print(
      'shapes ${shapes(square, square)} ${shapes(square, Square())} ${shapes(square, Circle())} '
      '${shapes(none, null)} ${shapes(square, none)} ${shapes(none, square)}');
  print(
      'bound ${anyOf(square, square)} ${anyOf<Shape?>(none, null)} ${anyOf<Shape?>(none, square)}');
  final p = SubPlain(1);
  print('plains ${plains(p, p)} ${plains(p, SubPlain(1))} ${plains(p, null)} '
      '${plains(const Plain(3), const Plain(3))}');
  print(
      'with any ${plainAny(p, p)} ${plainAny(p, 1)} ${plainAny(null, null)} ${plainAny(p, 'x')} '
      '${plainAny(null, 0)} ${plainAny(null, '')} ${plainAny(null, false)} ${plainAny(p, [
        p
      ])}');
  print(
      'nodes ${nodes(Valued(1), Valued(1))} ${nodes(Valued(1), Valued(2))} ${nodes(Leaf(), Leaf())} '
      '${nodes(Leaf(), Valued(1))}');
  final mock = Mock();
  print(
      'mock ${nodes(mock, mock)} ${nodes(mock, Mock())} ${nodes(mock, Leaf())}');
  print(
      'animals ${animals(Dog('a'), Dog('a'))} ${animals(Dog('a'), Dog('b'))} ${animals(null, null)} '
      '${animals(Dog('a'), null)}');
  final Base low = Low(1), claims = Claims();
  print(
      'bases ${low == Low(1)} ${low == Base(1)} ${Base(1) == low} ${low == Low(2)} '
      '${claims == Base(1)} ${Base(1) == claims} ${claims == claims}');
  final l = [1];
  print('lists ${lists(l, l)} ${lists(l, [
        1
      ])} ${lists(null, null)} ${lists(l, null)}');
  print(
      'boxes ${Box(1).same(1)} ${Box('a').same('a')} ${Box(p).same(p)} ${Box<Plain>(p).same(Plain(1))} '
      '${Box<Node>(Valued(1)).same(Valued(1))} ${Box(0.0 / 0.0).same(0.0 / 0.0)} ${Box<num>(1).same(1.0)}');
  final b = Box(1);
  print('same box ${b.sameBox(b)} ${b.sameBox(Box(1))}');

  final values = <Object?>[
    1, 1.5, -2.5, 0.0 / 0.0, 0.25, 'a', '', true, null, p, const Plain(1),
    Box(1), Box<num>(1), //
    Box(Box('a')), Kind.a, (1, 'a'), (x: 1, 2), () => 1, main, Typed(),
    const FakeType(2), int, Symbol('s'),
    square, mock, Dog('a'), DateTime(0), Duration.zero, StateError('x'),
    BigInt.one,
  ];
  for (var round = 0; round < 2; round++) {
    final row = StringBuffer();
    for (final a in values) {
      var n = 0;
      for (final b in values) {
        if (a.runtimeType == b.runtimeType) n++;
      }
      row.write('$n ');
    }
    print('equal types $row');
  }
  print([
    1.runtimeType == int, 1.5.runtimeType == double, 'a'.runtimeType == String,
    true.runtimeType == bool, //
    null.runtimeType == Null, p.runtimeType == SubPlain, p.runtimeType == Plain,
    Box(1).runtimeType == Box<int>, Box<num>(1).runtimeType == Box<int>,
    Kind.a.runtimeType == Kind,
    (1, 'a').runtimeType == (2, 'b').runtimeType,
    (1, 2).runtimeType == (1, 'a').runtimeType,
    <int>[].runtimeType == <int>[1].runtimeType,
    <int>[].runtimeType == <num>[].runtimeType,
  ]);
  for (final v in values) {
    if (v is! Function && v is! BigInt && v is! Type) print('${v.runtimeType}');
  }
  final Type own = Typed().runtimeType;
  print(
      'own $own ${types(own, own)} ${types(own, int)} ${types(int, own)} ${types(own, const FakeType(9))} '
      '${types(String, String)} ${types(Box<int>, Box<int>)} ${types(Box<int>, Box<num>)}');
  final counts = <Type, int>{};
  for (final v in values) {
    if (v is! Typed) counts[v.runtimeType] = (counts[v.runtimeType] ?? 0) + 1;
  }
  print(
      '${counts[int]} ${counts[double]} ${counts[String]} ${counts[Box<int>]} ${counts[Null]}');
}
