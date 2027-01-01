// JS286. In production the static fields of a class are properties of its
// library object, under names of the emitter's own. Each keeps its own state,
// its first read, its failed initializations and its name.
import 'late_part.dart' deferred as remote;
import 'same_names.dart' as other;

int evaluations = 0;
T trace<T>(String what, T value) {
  evaluations++;
  print('init $what');
  return value;
}

class Counter {
  static int literal = 1;
  static int computed = trace('computed', 10);
  static final List<int> list = trace('list', [1, 2, 3]);
  static String? nothing;
  static const Duration second = Duration(seconds: 1);
  static const names = ['a', 'b'];
  static late int later;
  static late final int once = trace('once', 7);
  static int Function(int) twice = (x) => x * 2;
  static int _private = 5;

  static int all() => literal + computed + list.length + _private;
}

// The same names as the superclass: other variables.
class Sub extends Counter {
  static int literal = 100;
  static int computed = trace('Sub.computed', 200);
  static int nothing = 300;
}

// `A$b.c`, `A.b$c` and the function `A$b$c` ask for the same name.
class A$b {
  static int c = 1;
  static int c$ = trace(r'A$b.c$', 2);
}

class A {
  static int b$c = 3;
  static int b$c$ = trace(r'A.b$c$', 4);
}

String A$b$c() => 'function';

// Instance members with the names that the fields of `Holder` have on the
// library object: two of them may share a short name, the fields may not.
class Left {
  int Holder$left = 0;
}

class Right {
  int Holder$right = 0;
}

class Holder {
  static final List<int> left = [11];
  static final List<int> right = [22];
}

// Names that every JavaScript function has, and one of `Object.prototype`.
class Names {
  static int length = 1;
  static int name = trace('name', 2);
  static int prototype = 3;
  static int caller = trace('caller', 4);
  static int arguments = 5;
  static int constructor = 6;
  static int __proto__ = trace('__proto__', 7);
}

// A final field and a setter with its name are one property.
class Pair {
  static final int value = trace('value', 1);
  static set value(int v) => print('Pair.value = $v');
  static const fixed = 2;
  static set fixed(int v) => print('Pair.fixed = $v');
}

int attempts = 0;

class Failing {
  static int value = attempts++ < 2 ? throw StateError('attempt $attempts') : attempts;
  static int written = _write();
  static int _write() {
    written = 50;
    return 60;
  }
}

mixin M {
  static final Map<String, int> table = trace('table', {'m': 1});
  static int hits = 0;
}

class Mixed with M {
  int get hash => M.table.length;
}

extension type Id(int value) {
  static int next = 1;
  static final Id first = trace('first', Id(next++));
}

class Box<T> {
  static final List<Object> made = trace('made', []);
  Box() {
    made.add(T);
  }
}

enum Plain { a, b, length, name_ }

enum Planet {
  earth('Earth', 3),
  mars('Mars', 4);

  const Planet(this.label, this.order);
  final String label;
  final int order;
  static final Map<String, Planet> byLabel = {for (final p in values) p.label: p};
  static Planet home = earth;
}

enum Kind<T> {
  number<int>(),
  text<String>();

  const Kind();
  Type get type => T;
}

String nameOf(Planet p) => switch (p) {
      Planet.earth => 'earth!',
      Planet.mars => 'mars!',
    };

Future<void> main() async {
  print('start');
  print(Counter.literal++ + ++Counter.literal);
  print([Counter.all(), Counter.all()]);
  Counter.computed += 5;
  Counter.list[1] = 20;
  Counter.nothing ??= 'first';
  Counter.nothing ??= 'second';
  Counter.later = 9;
  Counter.later -= 1;
  print([Counter.computed, Counter.list, Counter.nothing, Counter.later, Counter.once, Counter.once]);
  print([Counter.second, identical(Counter.second, const Duration(seconds: 1)), Counter.names[1]]);
  print(Counter.twice(4));
  Counter.twice = (x) => x * 3;
  print([4, 5].map(Counter.twice).toList());

  print([Sub.literal, Sub.nothing]);
  Sub.computed = 7; // A write does not run the initializer.
  Sub.literal--;
  print([Sub.literal, Sub.computed, Counter.literal, Counter.computed]);

  A$b.c += 10;
  A.b$c += 20;
  print([A$b.c, A$b.c$, A.b$c, A.b$c$, A$b$c()]);

  print([Holder.left, Holder.right, Left().Holder$left++, ++Right().Holder$right]);

  Names.caller = (Names.length = 10) + 30;
  print([Names.length, Names.name, Names.prototype, Names.caller, Names.arguments]);
  Names.__proto__++;
  print([Names.constructor, Names.__proto__]);

  Pair.value = 3;
  Pair.fixed = 4;
  print([Pair.value, Pair.fixed]);

  for (var i = 0; i < 4; i++) {
    try {
      print(Failing.value);
    } on StateError catch (e) {
      print(e.message);
    }
  }
  print([Failing.written, Failing.written]);

  M.hits++;
  M.table['n'] = 2;
  print([M.hits, M.table, Mixed().hash]);
  print([Id.first.value, Id.next]);
  Box<int>();
  Box<String>();
  print(Box.made);

  print([for (final p in Plain.values) '${p.index}${p.name}']);
  print([Plain.length == Plain.values[2], identical(Plain.a, Plain.values.first)]);
  print([Planet.byLabel['Mars'], Planet.home.label, nameOf(Planet.home)]);
  Planet.home = Planet.values.last;
  print([Planet.home, nameOf(Planet.home), identical(Planet.values, Planet.values)]);
  print([for (final k in Kind.values) k.type]);

  other.Counter.literal += 1000;
  print([other.Counter.literal, other.Counter.computed, Counter.literal]);

  await remote.loadLibrary();
  print([remote.Remote.calls, remote.Remote.state, remote.Remote.next(), remote.Remote.next()]);
  remote.Remote.state.add('main');
  print([remote.Remote.state, remote.Level.high.weight, remote.Level.values.length]);
  print(evaluations);
}
