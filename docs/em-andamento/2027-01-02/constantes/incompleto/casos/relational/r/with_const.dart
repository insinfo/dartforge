// definicoes: size=7 name=seven
// The operand of a relational pattern and the key of a map pattern are constants of any
// form. What the compiler evaluates as a call needs no `const` there: a constructor of an
// extension type and a query of the environment.
extension type const Meters(int value) {
  const Meters.named(this.value);
  const Meters.twice(int half) : value = half * 2;
  const Meters.to(int other) : this(other);
  const Meters.positive(this.value) : assert(value > 0);
  const factory Meters.other(int value) = Meters;

  bool operator <(Meters other) => value < other.value;
}

extension type const Box<T>(T value) {}

extension type const Of(Point point) {}

class Point {
  const Point(this.x);
  final int x;

  @override
  bool operator ==(Object other) => other is Point && other.x == x;

  @override
  int get hashCode => x;
}

const four = 4;

String relational(Object? o) => switch (o) {
      == const Meters(1) => 'one',
      == const Meters(2) => 'two',
      == const Meters.named(3) => 'three',
      == const Meters.other(four) => 'four',
      == const Meters.to(5) => 'five',
      == const Meters.twice(3) => 'six',
      == const int.fromEnvironment('size') => 'the size',
      == const Meters.positive(8) => 'eight',
      == const Meters(9).value + 1 => 'ten',
      == const Box<String>('box') => 'box',
      == const Box(2.5) => 'inferred box',
      == const Of(const Point(1)) => 'point',
      == const String.fromEnvironment('name') => 'the name',
      == const String.fromEnvironment('none', defaultValue: 'nothing') => 'no name',
      == '${const Meters(3)} ${const int.fromEnvironment('size')}' => 'text',
      == (const Meters(1), b: const bool.hasEnvironment('size')) => 'record',
      == (false ? const Meters(0) : 11) => 'eleven',
      _ => 'other',
    };

String keys(Map<Object?, int> map) => switch (map) {
      {const Meters(1): final n} => 'one $n',
      {const Meters.twice(1): final n} => 'two $n',
      {const Box('a'): final n} => 'a $n',
      {const int.fromEnvironment('size'): final n} => 'the size $n',
      {const String.fromEnvironment('name'): final n, const Of(const Point(3)): final m} =>
        'the name $n, point $m',
      _ => 'other',
    };

String below(Meters m) => switch (m) {
      < const Meters(3) => 'below 3',
      < const Meters.twice(3) => 'below 6',
      _ => 'not below 6',
    };

void main() {
  final values = [
    for (var i = 1; i < 13; i++) i,
    'box',
    2.5,
    const Point(1),
    Point(1),
    Point(2),
    'seven',
    'nothing',
    '3 7',
    (1, b: true),
    (1, b: false),
    null,
  ];
  for (final value in values) {
    print(
        '${value is Point ? 'Point ${value.x}' : value}: ${relational(value)}');
  }
  print(keys({1: 10}));
  print(keys({2: 20}));
  print(keys({'a': 30}));
  print(keys({7: 70}));
  print(keys({'seven': 7, Point(3): 3}));
  print(keys({'seven': 7}));
  for (var i = 2; i < 7; i += 2) {
    print(below(Meters(i)));
  }
}
