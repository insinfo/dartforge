// The pattern `[]` matches a list whose `length` is zero or less.
import 'dart:collection';

int reads = 0;

class Odd extends ListBase<int> {
  Odd(this.size);

  final int size;

  @override
  int get length {
    reads++;
    return size;
  }

  @override
  set length(int value) => throw UnsupportedError('length');

  @override
  int operator [](int index) => index;

  @override
  void operator []=(int index, int value) => throw UnsupportedError('[]=');
}

String expression(List<int> l) => switch (l) {
      [] => 'empty',
      [_, ...] => 'some',
    };

String statement(Object l) {
  switch (l) {
    case [_]:
      return 'one';
    case []:
      return 'empty';
    case [_, _, ...]:
      return 'more';
    default:
      return 'other';
  }
}

String test(List<int> l) {
  if (l case []) return 'empty';
  if (l case [...]) return 'any';
  return 'none';
}

String nested((Object, List<int>) pair) => switch (pair) {
      (_, []) => 'empty',
      ([], _) => 'first empty',
      _ => 'other',
    };

String ordered(List<int> l) => switch (l) {
      List<int>(length: 1) => 'one',
      [_, ...] => 'some',
      [] => 'empty',
    };

String declared(List<int> l) {
  try {
    final [] = l;
    return 'matches';
  } on StateError {
    return 'no match';
  }
}

void main() {
  for (final size in [-9223372036854775808, -1, 0, 1, 2]) {
    final l = Odd(size);
    reads = 0;
    final found = [
      expression(l),
      statement(l),
      test(l),
      ordered(l),
      declared(l)
    ];
    print('$size $found ${nested((l, l))} ${nested((l, [1]))} $reads');
  }
  print([
    ordered([]),
    ordered([1, 2]),
    declared([]),
    declared([1])
  ]);
  print([
    expression([]),
    statement(const <int>[]),
    test([1]),
    statement('a')
  ]);
}
