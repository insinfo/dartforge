// Loops over core lists with a `case` in the body: patterns over numbers that call nothing, and ones that look like them but run code that changes the list.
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
  static const Object ten = Same(10);
  static const int nine = 9;
  @override
  bool operator ==(Object other) => shrink() || other == v;
  @override
  int get hashCode => v;
}

const Object same = Same(10);
const Object plain = 10;
const int seven = 7;
const double half = 0.5;
const String text = 'ten';

extension on bool {
  bool operator <(bool other) => shrink() || (!this && other);
  int get size => shrink() ? 1 : 2;
}

extension on int {
  int get twice => shrink() ? 0 : this * 2;
}

int constants(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    if (xs[i] case 3 || seven || Same.nine || -1) s += i;
    if (xs[i] case text || null || 'x') s += 1000;
    if (xs[i] case 2.0) s += 100;
  }
  return s;
}

int relations(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v case >= 2 && < seven && != 4) s += v;
    if (v case > 2.5 || == -1) s += 100 * v;
    if (v case (> 8 && <= Same.nine)) {
      s += 10000;
    } else if (v case < 0) {
      s -= xs[i];
    }
  }
  return s;
}

int variables(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    if (xs[i] case final v when v > 3 && i < 30) {
      s += v;
      xs[i] = v + 1;
    } else if (xs[i] case int v && > 1) {
      var w = v;
      w += xs[i];
      s += w * 10;
    }
    if (i case int() when s > 0) s += 1;
    if (i case num _) s += 1;
    if (i case double _) s += 100000;
  }
  return s;
}

String doubles(List<double> xs) {
  var s = '';
  var t = 0.0, n = 0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v case > half && < 1e300) t += v;
    if (v case 0 || 1.5) n += 1;
    if (v case double.infinity) n += 10;
    if (v case double.nan) n += 100;
    if (v case != double.nan) n += 1000;
    if (v case <= 0) n += 10000;
    if (v case final double w when w != w) n += 100000;
  }
  s += '$t $n';
  return s;
}

int large(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v case > 9007199254740992.0) s += 1;
    if (v case 9007199254740992.0) s += 10;
    if (v case >= 4611686018427387903) s += 100;
    if (v case < 4611686018427387904.0) s += 1000;
    if (v case == 4611686018427387904.0) s += 10000;
  }
  return s;
}

// The `==` of a class of the program, by three names.
int bareConstant(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v case same) s += 1;
    s += xs[i];
  }
  return s;
}

int memberConstant(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v case > 1000 || Same.ten) s += 1;
    s += xs[i];
  }
  return s;
}

int writtenConstant(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v case const Same(10)) s += 1;
    s += xs[i];
  }
  return s;
}

int localConstant(List<int> xs) {
  const Object seven = Same(10);
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v case seven) s += 1;
    s += xs[i];
  }
  return s;
}

int constantOfTheBody(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    const seven = Same(10);
    final v = xs[i];
    if (v case seven) s += 1;
    s += xs[i];
  }
  return s;
}

int openConstant(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v case plain) s += 1;
    s += xs[i];
  }
  return s;
}

int extensionOperator(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    final b = xs[i] > 5;
    if (b case < true) s += 1;
    s += xs[i];
  }
  return s;
}

int extensionGetter(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    final b = xs[i] > 5;
    if (b case bool(size: 2)) s += 1;
    s += xs[i];
  }
  return s;
}

int getterInGuard(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    if (xs[i] case final v when v.twice > 3) s += v;
    s += xs[i];
  }
  return s;
}

int callInBranch(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    if (xs[i] case > 1) {
      if (shrink()) s += 1;
    }
    s += xs[i];
  }
  return s;
}

// The name `calls` is the variable of the pattern in the branch and the
// top-level one in the `else`.
int shadow(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    if (xs[i] case final calls when calls > 5) {
      s += calls;
    } else {
      s += calls;
    }
  }
  return s;
}

int counter(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    if (xs[i] case 5 when (i = 40) > 0) s += 1;
    s += xs[i];
  }
  return s;
}

int list(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    if (i case 5 when (xs = [1]).length == 1) s += 1;
    s += xs[i];
  }
  return s;
}

// The variable of the pattern has the name of the counter: an index by it is checked.
var done = 0;

int listGuard(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    if (xs[i] case final i when i < xs.length) s += done = xs[i];
    s += 1000 * xs[i];
  }
  return s;
}

int listBranch(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    if (xs[i] case int i && >= 0) {
      s += done = xs[i];
    } else {
      s += 1000 * xs[i];
    }
  }
  return s;
}

int listWritten(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    if (xs[i] case var i when i != 2) {
      i += 3;
      xs[i] = done = s;
    }
    s += xs[i] + i;
  }
  return s;
}

int typedGuard(Int64List xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    if (xs[i] case final i when i < xs.length) s += done = xs[i];
    s += 1000 * xs[i];
  }
  return s;
}

int typedBranch(Int64List xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    if (xs[i] case int i && >= 0) {
      s += done = xs[i];
    } else {
      s += 1000 * xs[i];
    }
  }
  return s;
}

int typedWritten(Int64List xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    if (xs[i] case var i when i != 2) {
      i += 3;
      xs[i] = done = s;
    }
    s += xs[i] + i;
  }
  return s;
}

void own(String name, int Function(List<int>) f, int Function(Int64List) g) {
  for (final xs in [
    [1, 0, 3, 2],
    [1, 2, 0, -1],
    [0, 2, 4, 1],
    [1, 9223372036854775807, 0],
    [-3, -2, 2, -1],
  ]) {
    for (final (kind, call, ys) in [
      ('List', f, [...xs]),
      ('Int64List as List', f, Int64List.fromList(xs)),
      ('Int64List', (List<int> l) => g(l as Int64List), Int64List.fromList(xs)),
    ]) {
      done = -7;
      try {
        print('$name $kind ${call(ys)} $done $ys');
      } on RangeError {
        print('$name $kind RangeError $done $ys');
      }
    }
  }
}

void run(String name, int Function(List<int>) f) {
  calls = 0;
  shared = [for (var i = -2; i <= 12; i++) i];
  try {
    print('$name ${f(shared)} ${shared.length} $calls');
  } on RangeError {
    print('$name RangeError ${shared.length} $calls');
  }
}

void main() {
  run('constants', constants);
  run('relations', relations);
  run('variables', variables);
  print(doubles([0.0, -0.0, 1.5, 0.25, -3.5, double.nan, double.infinity, 7]));
  print(large([
    9007199254740991,
    9007199254740992,
    9007199254740994,
    4611686018427387904,
    -9223372036854775808,
  ]));
  run('bareConstant', bareConstant);
  run('memberConstant', memberConstant);
  run('writtenConstant', writtenConstant);
  run('localConstant', localConstant);
  run('constantOfTheBody', constantOfTheBody);
  run('openConstant', openConstant);
  run('extensionOperator', extensionOperator);
  run('extensionGetter', extensionGetter);
  run('getterInGuard', getterInGuard);
  run('callInBranch', callInBranch);
  run('shadow', shadow);
  run('counter', counter);
  run('list', list);
  own('guard', listGuard, typedGuard);
  own('branch', listBranch, typedBranch);
  own('written', listWritten, typedWritten);
}
