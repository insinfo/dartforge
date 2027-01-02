// A constant is evaluated only where the chosen sides of `?:`, `&&`, `||`, `??` and `if`
// reach. The other sides are not evaluated: they may fail, or read what no constant can.

const dynamic text = 'a';
const List<int> numbers = [1, 2];
const String? none = null;
const bool yes = true, no = false;

class C {
  const C([this.v = 0]);
  const C.checked(this.v) : assert(v > 0, 'never evaluated');
  final int v;
  static int changed = 1;
  static final int once = 2;
  static int get computed => 3;
  int get more => v + 1;
  @override
  String toString() => 'C($v)';
}

class Field {
  const Field();
  Field.plain();
  final Object? chosen = yes ? 'first' : 'a'.isEmpty;
  final Object? other = no ? C.once : 'second';
}

// The fields fail only for who creates the object.
class Failing {
  const Failing();
  final int quotient = 1 ~/ 0;
}

class Initializer {
  const Initializer(int p, List<int> l)
      : a = p > 0 ? p : 'a'.isEmpty,
        b = no && C.changed == p,
        c = p == 0 ? l[0] : p;
  final Object a, b, c;
}

class Mark {
  const Mark(this.value);
  final Object? value;
}

enum E {
  a(yes ? 1 : 1 ~/ 0),
  b(none ?? 'b');

  const E(this.value);
  final Object? value;
}

const conditional = yes ? null : C(text);
const conditionalElse = no ? const C(text) : 1;
const nested = yes ? (no ? [1 ~/ 0] : 'inner') : 'a'.isEmpty;
const and = no && 'a'.isEmpty;
const or = yes || 1 ~/ 0 == 0;
const ifNull = 'left' ?? C(text);
const assertion = yes ? null : C.checked(0);
const sets = yes ? null : {1, 1};
const maps = yes ? null : {1: 2, 1: 3};
const statics = yes ? 'kept' : [C.changed, C.once, C.computed];
const member = yes ? 'kept' : C().more;
const element = yes ? 'kept' : numbers[7];
const field = yes ? 'kept' : (1, 2).$1;
const tear = yes ? 'kept' : 'a'.toUpperCase;
const chosenSwitch = yes ? 'kept' : switch (1) { _ => 2 };
const increment = yes ? 'kept' : C.changed++;
const interpolated = yes ? 'kept' : '${'a'.isEmpty}';

const list = [if (no) C(text), if (yes) 1 else 1 ~/ 0, 2];
const set = {if (no) 'a'.isEmpty, if (yes) 1 else C(text), 2};
const map = {
  if (no) 1 ~/ 0: 1,
  1: no ? C(text) : 2,
  if (yes) 3: 4 else 3: 1 ~/ 0
};
const deep = [
  C(1),
  (yes ? 1 : 1 ~/ 0, [if (no) C(text)]),
  {
    'k': no ? 1 ~/ 0 : {2}
  },
];

Object? defaults([
  Object? x = yes ? null : const C(text),
  Object? y = no ? 'a'.isEmpty : 'y',
  Object? z = none ?? 'z',
]) =>
    '$x $y $z';

Object? named(
        {Object? x = yes ? 'x' : 1 ~/ 0, Object? y = no && 'a'.isEmpty}) =>
    '$x $y';

@Mark(yes ? 1 : 1 ~/ 0)
void marked() {}

int runs = 0;
Object? never() {
  runs++;
  return null;
}

// What an operand of a pattern does not evaluate may be anything.
String operand(Object? o) => switch (o) {
      == (yes ? 1 : never()) => 'one',
      == (no ? runs : 'two') => 'two',
      {(yes ? 'k' : never()): final v} => 'map $v',
      const (yes ? 3 : 'a'.isEmpty) => 'three',
      _ => 'other',
    };

Future<void> main() async {
  print([conditional, conditionalElse, nested, and, or, ifNull]);
  print([assertion, sets, maps, statics, member, element, field]);
  print([tear, chosenSwitch, increment, interpolated, C.changed]);
  print([list, set, map, deep]);
  print([defaults(), named()]);
  print([const Field().chosen, const Field().other, Field.plain().chosen]);
  print(Initializer(3, [5]).a);
  const i = Initializer(4, numbers);
  print([i.a, i.b, i.c]);
  print([for (final e in E.values) e.value]);
  print([
    operand(1),
    operand('two'),
    operand({'k': 9}),
    operand(3),
    operand(4),
    runs
  ]);
  const local = yes ? 'local' : 'a'.isEmpty;
  const waits = no && 'a'.isEmpty ? null : [if (no) numbers[9], local];
  print(waits);
  print(identical(const <Object>[if (no) C(text)], const <Object>[]));
  marked();
  try {
    print(Failing().quotient);
  } on UnsupportedError {
    print('fails');
  }
  await null;
}
