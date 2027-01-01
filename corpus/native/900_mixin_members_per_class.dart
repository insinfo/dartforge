// The body of a mixin (or of an abstract superclass) is compiled once and, in
// production, copied for the classes that apply it (N203). What a copy may not change:
// the fields and members it reaches through `this`, `super` inside the mixin, static
// members, closures and tear-offs, `noSuchMethod`, and the receivers that are not the
// class of the copy.
import 'dart:collection';

mixin Counted {
  int count = 0;
  int get step;
  static int total = 0;
  int add(int times) {
    for (var i = 0; i < times; i++) {
      count += step;
      total++;
    }
    return count;
  }

  int Function(int) get adder => add;
  int Function() later() => () => count + step;
  String describe() => '$runtimeType $count/$step ${label()}';
  String label() => 'counted';
}

class Base {
  final String name;
  Base(this.name);
  String label() => 'base $name';
  int weigh(Base other) => other.name.length;
}

class One extends Base with Counted {
  One() : super('one');
  @override
  int get step => 1;
}

class Two extends Base with Counted {
  double before = 1.5;
  @override
  int step = 2;
  Two() : super('two');
  @override
  String label() => '${super.label()} of two';
}

/// Inherits the application and changes a member the mixin reads.
class Three extends Two {
  @override
  int get step => super.step + 1;
  @override
  set step(int value) => super.step = value * 10;
}

mixin Loud on Base {
  @override
  String label() => '${super.label().toUpperCase()}!';
  @override
  int weigh(Base other) => super.weigh(other) + (identical(this, other) ? 100 : 0);
}

class LoudOne extends One with Loud {}

class LoudTwo extends Two with Loud {}

/// `step` answers through `noSuchMethod`.
class Dynamic extends Base with Counted {
  Dynamic() : super('dynamic');
  @override
  dynamic noSuchMethod(Invocation i) => i.memberName == #step ? 7 : super.noSuchMethod(i);
}

abstract class Shape {
  double get width;
  double get height;
  double area() => width * height;
  bool larger(Shape other) => area() > other.area();
  int depth(int n) => n == 0 ? width.toInt() : 1 + depth(n - 1);
}

class Square extends Shape {
  @override
  final double width;
  Square(this.width);
  @override
  double get height => width;
}

class Rect extends Shape {
  int tag = 0;
  @override
  final double height;
  @override
  final double width;
  Rect(this.width, this.height);
}

mixin Failing {
  int get at;
  int fail() => throw StateError('at $at');
}

class FailA with Failing {
  @override
  int get at => 1;
}

class FailB with Failing {
  int pad = 0;
  @override
  int at = 2;
}

class Key {
  final int a, b;
  const Key(this.a, this.b);
  @override
  int get hashCode => a * 31 + b;
  @override
  bool operator ==(Object other) => other is Key && a == other.a && b == other.b;
  @override
  String toString() => 'Key($a, $b)';
}

/// A program class over the mixins of the SDK.
class Squares extends Object with MapMixin<int, int> {
  final Map<int, int> extra = {};
  @override
  int? operator [](Object? key) => extra[key] ?? (key is int ? key * key : null);
  @override
  void operator []=(int key, int value) => extra[key] = value;
  @override
  Iterable<int> get keys => [1, 2, 3].followedBy(extra.keys);
  @override
  int? remove(Object? key) => extra.remove(key);
  @override
  void clear() => extra.clear();
}

void maps() {
  final maps = <Map<Object?, int>>[
    {},
    LinkedHashMap(equals: (a, b) => '$a' == '$b', hashCode: (a) => '$a'.length),
    LinkedHashMap.identity(),
    HashMap(),
    SplayTreeMap((a, b) => '$a'.compareTo('$b')),
  ];
  for (final m in maps) {
    for (var i = 0; i < 40; i++) {
      m[Key(i % 7, i % 3)] = i;
      m[i % 5] = i;
      m['s${i % 4}'] = i;
    }
    m[null] = -1;
    m.remove(Key(1, 1));
    m.remove(2);
    print([m.length, m[Key(3, 0)], m[3], m['s2'], m[null], m[Key(1, 1)], m[9]]);
    if (m is! HashMap || m is LinkedHashMap) {
      print(m.values.fold<int>(0, (a, b) => a * 3 % 1000 + b));
    }
    var changed = 'no error';
    try {
      for (final k in m.keys) {
        m[Key(99, k.hashCode & 1)] = 1;
        m[Key(98, 0)] = 1;
      }
    } on ConcurrentModificationError {
      changed = 'concurrent';
    }
    print(changed);
  }
  const fixed = {'k': 'a', 2: 'b', #s: 'c'};
  print([fixed['k'], fixed[2], fixed[Key(0, 0)], fixed[#s], fixed.length]);
  try {
    fixed[3] = 'x';
  } on UnsupportedError {
    print('fixed');
  }
  final sets = <Set<Object?>>[
    {},
    LinkedHashSet(equals: (a, b) => '$a' == '$b', hashCode: (a) => '$a'.length),
    LinkedHashSet.identity(),
    const {1, 2, 'three'},
  ];
  for (final s in sets) {
    try {
      print([s.add(Key(1, 1)), s.add(Key(1, 1)), s.add(2), s.add(2), s.add('2')]);
    } on UnsupportedError {
      print('fixed');
    }
    print([s.length, s.contains(Key(1, 1)), s.contains(2), s.contains('three'), s.lookup(2)]);
  }
  final squares = Squares();
  squares[10] = 5;
  print([squares.length, squares.containsKey(2), squares.containsValue(9), squares, squares[4]]);
}

void main() {
  final all = <Counted>[One(), Two(), Three(), LoudOne(), LoudTwo(), Dynamic()];
  for (var round = 0; round < 3; round++) {
    for (final c in all) {
      c.add(round + 1);
    }
  }
  for (final c in all) {
    final later = c.later();
    final adder = c.adder;
    print([c.describe(), adder(2), later(), adder == c.adder, (c as Base).weigh(c as Base)]);
  }
  (all[2] as Three).step = 4;
  print([all[2].describe(), Counted.total]);
  final shapes = <Shape>[Square(3), Rect(2, 5), Square(1.5)];
  for (final s in shapes) {
    print([s.area(), s.depth(4), [for (final o in shapes) s.larger(o)]]);
  }
  for (final f in <Failing>[FailA(), FailB()]) {
    try {
      f.fail();
    } on StateError catch (e, trace) {
      print(e.message);
      final first = trace.toString().split('\n').first;
      print(first.contains('Failing.fail') || !first.contains('.dart'));
    }
  }
  maps();
}
