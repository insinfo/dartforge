// Switches over numbers and bools, statement and expression: in loops over core lists, with what the body of the switch may run, and with constants that form a table, are far apart or repeat.
import 'dart:typed_data';

List<int> shared = [];
var calls = 0;

bool shrink() {
  calls++;
  if (calls == 4) {
    shared.clear();
    shared.addAll([1, 2, 3]);
  }
  return false;
}

class Same {
  final int v;
  const Same(this.v);
  @override
  bool operator ==(Object other) => shrink() || other == v;
  @override
  int get hashCode => v;
}

const Object same = Same(10);
const int seven = 7;
const Object alsoSeven = 7;

extension on int {
  int get twice => shrink() ? 0 : this * 2;
}

int statement(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    switch (xs[i]) {
      case 3 || 17:
        s += 1;
      case seven:
      case alsoSeven when i > 100:
        s += 20;
        break;
      case 3:
        s += 1000000;
      case < 0:
        s += 300;
        continue;
      case 2.0:
        s += 4000;
      case final v when v > 9 && v != 12:
        s += v * 10000;
      default:
        xs[i] = -xs[i];
    }
    s += xs[i];
  }
  return s;
}

int expression(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    s += switch (xs[i]) {
      < 0 => 1,
      seven || 8 => switch (i.isEven == (i & 1 == 0)) { true => 20, false => 30 },
      final v when v > 9 => v * 100,
      == 2.0 => xs[i] * 5000,
      _ => 7,
    };
    s += switch (i) { 0 => 1, 1 => 2, 2 => 4, 3 => 8, 4 => 16, 5 => 32, _ => 0 };
  }
  return s;
}

int numbers(List<double> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    switch (xs[i]) {
      case 0:
        s += 1;
      case 1 || 2.5:
        s += 10;
      case double.infinity:
        s += 100;
      case > 1 && < 4:
        s += 1000;
      case double.nan:
        s += 100000;
      case final v when v != v:
        s += 10000;
    }
  }
  return s;
}

int bools(List<bool> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    switch (xs[i]) {
      case true when i > 1:
        s += 1;
      case false:
        s += 10;
      case true:
        s += 100;
    }
    s += switch (xs[i]) { true => 1000, false => 2000 };
  }
  return s;
}

// The variable of the pattern has the name of the counter.
int ownCounter(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    switch (xs[i]) {
      case final i when i < 4:
        s += xs[i];
      case var i && > 5:
        i -= 6;
        s += 100 * xs[i];
      default:
        s += 1000 * i;
    }
  }
  return s;
}

int ownCounterTyped(Int64List xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    switch (xs[i]) {
      case final i when i < 4:
        s += xs[i];
      default:
        s += 1000 * i;
    }
  }
  return s;
}

// From here on, the switch runs code that changes the list or the loop.
int callInBody(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    switch (xs[i]) {
      case > 1:
        if (shrink()) s += 1;
    }
    s += xs[i];
  }
  return s;
}

int callInGuard(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    switch (xs[i]) {
      case > 1 when shrink():
        s += 1;
      default:
    }
    s += xs[i];
  }
  return s;
}

int callInPattern(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    switch (xs[i]) {
      case same:
        s += 1;
      case int(twice: 4):
        s += 2;
    }
    s += xs[i];
  }
  return s;
}

int callInExpression(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    s += switch (xs[i]) { const Same(10) => 1, > 3 when shrink() => 2, _ => xs[i].twice };
    s += xs[i];
  }
  return s;
}

// The name `calls` is the variable of a case, and the top-level one in the next.
int shadow(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    switch (xs[i]) {
      case final calls when calls > 5:
        s += calls;
      case 1:
        var calls = 50;
        s += calls;
      default:
        s += calls;
    }
  }
  return s;
}

int guardWrites(List<int> xs) {
  var s = 0, last = 0;
  for (var i = 0; i < xs.length; i++) {
    switch (xs[i]) {
      case 1 when (last = last + i) > 100:
        s += 1;
      case final v when (last += v) > 20:
        s += last;
        last = 0;
      case 1 || 2 when last > 0:
        s += 1000;
      case 5 when (i += 1) > 0:
        s += 100000;
    }
  }
  return s;
}

int labels(List<int> xs) {
  var s = 0;
  outer:
  for (var i = 0; i < xs.length; i++) {
    switch (xs[i]) {
      first:
      case 1:
        s += 1;
        continue third;
      case 2:
        s += 10;
        continue first;
      third:
      case 3:
      case 4:
        s += 100;
        continue outer;
      case 9:
        break outer;
      case final v when v < 0:
        s += 1000;
        continue last;
      last:
      default:
        s += 10000;
    }
    s += 100000;
  }
  return s;
}

int closures(List<int> xs) {
  final fs = <int Function()>[];
  for (var i = 0; i < xs.length; i++) {
    switch (xs[i]) {
      case var v when v > 9:
        fs.add(() => v += i);
      case var v && < 0:
        fs.add(() => v -= i);
    }
  }
  return fs.fold(0, (s, f) => s + f() + f());
}

// A table of constants, with a hole and a repeated one.
int table(int v) {
  switch (v) {
    case 0: return 5;
    case 1: return 3;
    case 2: return 8;
    case 3: return 1;
    case 4: return 9;
    case 5: case 6: return 2;
    case 8: return 7;
    case 9: return 4;
    case 4: return 1000;
    case 10: return 6;
    case -1: return 11;
    default: return -v;
  }
}

String far(int v) => switch (v) {
  -9223372036854775808 => 'least',
  9223372036854775807 => 'greatest',
  4611686018427387904 => '2^62',
  -4611686018427387905 => '-2^62-1',
  4294967296 => '2^32',
  0 => 'zero',
  1e3 => 'thousand',
  2147483648.0 => '2^31',
  _ => 'none',
};

String ofNullable(int? v) {
  switch (v) {
    case 1:
      return 'one';
    case null:
      return 'null';
    case 2.0:
      return 'two';
    case final w? when w > 5:
      return 'many $w';
    case int _:
      return 'some';
  }
}

String ofObject(Object? v) => switch (v) {
  1 => 'one',
  2.0 => 'two',
  true => 'true',
  same => 'same',
  null => 'null',
  const Same(3) => 'three',
  < 5 => 'never',
  int() => 'int',
  double() => 'double',
  _ => 'other',
};

extension on Object? {
  bool operator <(int other) => false;
}

void run(String name, int Function(List<int>) f, [List<int>? values]) {
  calls = 0;
  shared = [...?values];
  if (values == null) shared = [for (var i = -2; i <= 17; i++) i];
  try {
    print('$name ${f(shared)} ${shared.length} $calls');
  } on RangeError {
    print('$name RangeError ${shared.length} $calls');
  }
}

void main() {
  run('statement', statement);
  print(shared);
  run('expression', expression);
  print(numbers([0.0, -0.0, 1, 2.5, 3.5, double.infinity, double.nan, -7]));
  print(bools([true, false, true, true, false]));
  for (final xs in [
    [0, 1, 2, 3],
    [3, 2, 7, 9, 5],
    [4, 5, 1, -1],
    [0, 5, 4],
    [1, 9223372036854775807],
  ]) {
    run('ownCounter', ownCounter, xs);
    run('ownCounter', ownCounter, Int64List.fromList(xs));
    run('ownCounterTyped', (_) => ownCounterTyped(Int64List.fromList(xs)));
  }
  run('callInBody', callInBody);
  run('callInGuard', callInGuard);
  run('callInPattern', callInPattern);
  run('callInExpression', callInExpression);
  run('shadow', shadow);
  run('guardWrites', guardWrites);
  run('guardWrites', guardWrites, [1, 2, 1, 5, 8, 9, 1, 2]);
  run('labels', labels, [1, 2, 3, 4, 5, -1, 2, 9, 1]);
  run('closures', closures);
  print([for (var i = -3; i < 13; i++) table(i)]);
  print([table(-9223372036854775808), table(4294967296), table(4294967300)]);
  print([
    for (final v in [-9223372036854775808, 9223372036854775807, 4611686018427387904, -4611686018427387905, 4294967296, 0, 1000, 2147483648, 1])
      far(v),
  ]);
  print([1, 2, 3, 6, null].map(ofNullable).toList());
  calls = 10;
  print([1, 1.0, 2, 2.0, true, false, null, 3, 10, 4.5, 'x', const Same(3), const Same(10)].map(ofObject).toList());
}
