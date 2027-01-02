// What the objects of an enum hold: the arguments of each constant, also through a
// constructor that redirects, the index and the name. The inference reads them, and a
// field of which it missed a value would have a type too narrow: a test for `null` that
// is always true, an array that is none.
import 'dart:math' as math;

const int base = 40;

enum Planet {
  first(1, 2.5, label: 'a'),
  second(base + 2, 3, note: 'big', moons: ['m']),
  third.twice(4),
  fourth.of('x'),
  ;

  const Planet(this.mass, this.radius, {this.label = 'none', this.note, this.moons}) : area = radius * 2;
  const Planet.twice(int mass) : this(mass * 2, 1.5, label: 'twice');
  const Planet.of(String text)
      : mass = text.length,
        radius = 0.25,
        label = text,
        note = null,
        moons = const [],
        area = -1.5;

  final int mass;
  final double radius;
  final double area;
  final String label;
  final String? note;
  final List<String>? moons;
  final List<int> parts = const [1, 2, 3];

  factory Planet.at(int i) => values[i];
  static Planet heaviest() => values.reduce((a, b) => a.mass > b.mass ? a : b);
  double get weight => mass * radius;
}

mixin Named {
  String get shout => toString().toUpperCase();
}

enum Level with Named implements Comparable<Level> {
  low,
  high;

  @override
  int compareTo(Level other) => index - other.index;
}

enum Box<T extends Object> {
  number<int>(7),
  text<String>('seven'),
  list<List<int>>([7]),
  inferred(7.5);

  const Box(this.value);
  final T value;
  Type get type => T;
}

enum Call {
  plus(add),
  limit(math.max);

  const Call(this.run);
  final int Function(int, int) run;
}

int add(int a, int b) => a + b;

abstract class Shape {
  int get index;
}

enum Side implements Shape { left, right }

@pragma('dart2js:noInline')
int indexOf(Shape s) => s.index;

@pragma('dart2js:noInline')
Object? dynamicIndex(dynamic d) => d.index;

@pragma('dart2js:noInline')
bool big(int i) => i > 0x7FFFFFFF;

@pragma('dart2js:noInline')
String noteOf(Planet p) => p.note == null ? 'nothing' : p.note!.toUpperCase();

@pragma('dart2js:noInline')
int moonsOf(Planet p) {
  final moons = p.moons;
  return moons == null ? -1 : moons.length;
}

void main() {
  for (final p in Planet.values) {
    print('${noteOf(p)} ${moonsOf(p)}');
    print('${p.index} ${p.name} $p ${p.mass} ${p.radius} ${p.area} ${p.label} ${p.parts.length} ${p.weight}');
  }
  print(Planet.heaviest());
  print(Planet.at(3).label);
  for (final l in Level.values) {
    print('${l.shout} ${l.compareTo(Level.high)} ${l.index}');
  }
  for (final b in Box.values) {
    print('${b.value} ${b.type} ${b.runtimeType}');
  }
  for (final c in Call.values) {
    print(c.run(3, 4));
  }
  print(indexOf(Side.right));
  print(dynamicIndex(Side.right));
  print(dynamicIndex(Level.high));
  print(big(Planet.fourth.index));
  try {
    Planet.values.add(Planet.first);
  } catch (e) {
    print(e is UnsupportedError);
  }
  print(Planet.values.length);
  print(identical(Planet.values, Planet.values));
  print(Enum.compareByIndex(Side.left, Side.right));
  print(Level.values.byName('high').index);
}
