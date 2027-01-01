// `a + 'x'` with a `dynamic` left side runs the `+` of whatever `a` is: a user operator, the one of
// `String`, or the error of a number, a list or `null`.
class P {
  final String p;
  P(this.p);
  String operator +(String s) => '$p+$s';
}

class Length {
  int operator +(String s) => s.length;
}

class Pair {
  Object? operator +(Object? s) => ['pair', s];
}

class Missing {
  @override
  dynamic noSuchMethod(Invocation i) => 'missing ${i.memberName} ${i.positionalArguments}';
}

class Chain {
  P operator +(int s) => P('chain$s');
}

void main() {
  dynamic p = P('l');
  print(p + 'r');
  dynamic length = Length();
  int n = length + 'hello';
  print('${length + 'abc'} $n');
  dynamic pair = Pair();
  print('${pair + 'q'} ${pair + null} ${pair + 3}');
  dynamic missing = Missing();
  print(missing + 'z');
  dynamic s = 'str';
  print(s + 'x' + 'y');
  print('b' + s);
  dynamic chain = Chain();
  print(chain + 1 + 'end');

  for (final dynamic left in [
    3,
    2.5,
    [1],
    null,
    true
  ]) {
    try {
      print(left + 'x');
    } on TypeError {
      print('$left TypeError');
    } on NoSuchMethodError {
      print('$left NoSuchMethodError');
    }
  }

  dynamic a = 'x';
  a += 'y';
  print(a);
  a = P('q');
  a += 'w';
  print(a);
  a = Length();
  a += 'four';
  print(a);
  for (final dynamic left in [P('l'), 's']) {
    try {
      print(left + 3);
    } on TypeError {
      print('TypeError');
    }
  }
  final String? none = null;
  for (final dynamic left in [P('x'), 'y', Length()]) {
    print(left + '!');
    try {
      print(left + none);
    } on TypeError {
      print('TypeError');
    }
  }
  final m = <String, dynamic>{'k': P('m'), 'j': 'n'};
  m['k'] += 't';
  m['j'] += 't';
  print(m);

  known(4, 'text');
}

/// The compiler knows the values, but the static type of the left side is `dynamic`.
void known(int i, String s) {
  final x = i / 8;
  for (final Object? Function() f in [
    () => (1 as dynamic) + 'x',
    () => (i as dynamic) + s,
    () => (x as dynamic) * s,
    () => (x as dynamic) < s,
    () => (i as dynamic) & x,
    () => (1 as dynamic) | 2.5,
    () => (2.5 as dynamic) >> 1,
    () => (i as dynamic) << s,
    () => (i as dynamic) ~/ 3,
    () => (i as dynamic) + x,
    () => (s as dynamic) * s,
    () => (s as dynamic) * 2,
    () => (s as dynamic) + i,
    () => (true as dynamic) & i,
  ]) {
    try {
      print(f());
    } on TypeError {
      print('TypeError');
    } on NoSuchMethodError {
      print('NoSuchMethodError');
    }
  }
}
