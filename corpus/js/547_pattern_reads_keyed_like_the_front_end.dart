// What makes two reads of a pattern the same read, as in the front end
// (`MatchingCache`): an instance getter by its name alone, whatever type
// named it (an override, two interfaces, `List.length` and
// `Iterable.length`); an extension getter by the extension's member; a
// constant by its value. And when a pattern assignment writes its
// variables: at once, unless a `try` or a local function could see a
// failure halfway.
import 'dart:collection';

final log = <String>[];

String take() {
  final s = log.join(' ');
  log.clear();
  return s;
}

class A {
  int get x {
    log.add('A.x');
    return 1;
  }
}

class B extends A {
  @override
  int get x {
    log.add('B.x');
    return 2;
  }
}

class G<T> {
  final T v;
  G(this.v);
  T get x {
    log.add('G.x');
    return v;
  }
}

abstract class I1 {
  int get y;
}

abstract class I2 {
  int get y;
}

class Both implements I1, I2 {
  @override
  int get y {
    log.add('Both.y');
    return 7;
  }
}

abstract class E1 {}

abstract class E2 {}

class InBoth implements E1, E2 {}

extension OnE1 on E1 {
  int get foo {
    log.add('OnE1.foo');
    return 1;
  }
}

extension OnE2 on E2 {
  int get foo {
    log.add('OnE2.foo');
    return 2;
  }
}

class Counted extends ListBase<int> {
  final int size;
  Counted(this.size);
  @override
  int get length {
    log.add('length');
    return size;
  }

  @override
  set length(int v) {}
  @override
  int operator [](int i) {
    log.add('[$i]');
    return i * 10;
  }

  @override
  void operator []=(int i, int v) {}
}

class V {
  final int i;
  const V(this.i);
  @override
  bool operator ==(Object o) {
    log.add('V==');
    return o is V && o.i == i;
  }

  @override
  int get hashCode => i;
}

const one = V(1);
const alsoOne = one;

extension on String {
  bool operator <(String o) {
    log.add('ext<');
    return compareTo(o) < 0;
  }
}

class Box {
  int x;
  Box(this.x);
}

final box = Box(1);

extension on bool {
  bool operator >(bool o) {
    box.x = 2;
    return true;
  }
}

extension type Meters(int i) {
  int get doubled {
    log.add('Meters.doubled');
    return i * 2;
  }
}

extension type Feet(int i) {
  int get doubled {
    log.add('Feet.doubled');
    return i * 2 + 1;
  }
}

// A final field that a subclass overrides with a getter is not a plain
// read: it is read once, behind a flag, across the cases.
class Base {
  final int k;
  Base(this.k);
}

class Over extends Base {
  Over() : super(0);
  @override
  int get k {
    log.add('Over.k');
    return 5;
  }
}

String finals(Base b) => switch (b) {
      Base(k: 1) when no() => 'one',
      Base(k: 5) => 'five',
      _ => 'other',
    };

late void Function() peek;

class Pair {
  final int a0, b0;
  Pair(this.a0, this.b0);
  int get a {
    peek();
    return a0;
  }

  int get b {
    peek();
    return b0;
  }
}

bool no() => false;

String overridden(Object o) => switch (o) {
      B(x: 5) => 'b5',
      A(x: 4) => 'a4',
      B(x: 3) => 'b3',
      _ => 'none',
    };

String generic(Object o) => switch (o) {
      G<int>(x: 5) => 'five',
      G<num>(x: 4) => 'four',
      G(x: var v) => 'g $v',
      _ => 'none',
    };

String interfaces(Object o) => switch (o) {
      I1(y: 5) => 'five',
      I2(y: var v) => 'i2 $v',
      _ => 'none',
    };

String extensions(Object o) => switch (o) {
      E1(foo: 5) => 'five',
      E2(foo: var v) => 'e2 $v',
      _ => 'none',
    };

String lengths(Object o) => switch (o) {
      Counted(length: 3) => 'three',
      Iterable(length: 4) => 'four',
      [_, var b] => 'two $b',
      [] => 'empty',
      _ => 'other',
    };

String constants(Object o) {
  switch (o) {
    case one when no():
      return 'one';
    case const V(1) when no():
      return 'V(1)';
    case alsoOne:
      return 'alias';
  }
  return 'none';
}

String spaces(Object o) {
  switch (o) {
    case 'a b' when no():
      return 'spaced';
    case 'ab':
      return 'joined';
  }
  return 'none';
}

String mapKeys(Map<String, Object> m) => switch (m) {
      {'x y': 1} => 'spaced',
      {'xy': var v} => 'joined $v',
      _ => 'none',
    };

String brackets(Map<String, Object> m) => switch (m) {
      {'a][0': 5} => 'first',
      {'a': [var y]} => 'second $y',
      _ => 'none',
    };

String extensionOperator(String s) {
  switch (s) {
    case < 'b' when no():
      return 'first';
    case < 'b':
      return 'second';
  }
  return 'none';
}

String extensionGuard(Box v) {
  switch (v) {
    case Box(x: 1) when (true > false) && no():
      return 'guarded';
    case Box(x: 1):
      return 'cached';
  }
  return 'none';
}

String extensionTypes(int o) => switch (o) {
      Meters(doubled: 100) => 'meters',
      Feet(doubled: var d) => 'feet $d',
    };

void assignments() {
  var a = 0, b = 0;
  peek = () => log.add('peek a=$a b=$b');
  Pair(a: a, b: b) = Pair(10, 20);
  print('$a $b ${take()}');
  try {
    Pair(a: a, b: b) = Pair(30, 40);
  } catch (_) {}
  print('$a $b ${take()}');
  void local() {
    Pair(a: a, b: b) = Pair(50, 60);
  }

  local();
  print('$a $b ${take()}');
  try {
    dynamic bad = (70, 'x');
    (a, b) = bad;
  } catch (_) {
    print('failed $a $b');
  }
}

void labeled() {
  final seen = <String>[];
  outer:
  switch (G(1) as Object) {
    case G(x: 1):
      for (var j = 0; j < 5; j++) {
        if (j == 2) break outer;
        seen.add('j$j');
      }
      seen.add('after');
    default:
      seen.add('default');
  }
  print(seen);
}

void main() {
  print('${overridden(B())} ${take()}');
  print('${overridden(A())} ${take()}');
  print('${generic(G<int>(1))} ${take()}');
  print('${interfaces(Both())} ${take()}');
  print('${extensions(InBoth())} ${take()}');
  print('${lengths(Counted(2))} ${take()}');
  print('${lengths(Counted(0))} ${take()}');
  print('${constants(const V(1))} ${take()}');
  print(spaces('a b'));
  print(mapKeys({'x y': 5, 'xy': 9}));
  print(brackets({'a][0': 1, 'a': [7]}));
  print('${extensionOperator('a')} ${take()}');
  print('${extensionGuard(box)} ${box.x}');
  print('${extensionTypes(10)} ${take()}');
  print('${extensionTypes(50)} ${take()}');
  print('${finals(Over())} ${take()}');
  print('${finals(Base(1))} ${take()}');
  assignments();
  labeled();
}
