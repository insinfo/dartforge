// A bare name in a pattern that may not match is a constant, not a new
// variable: a function that has the pattern reads the constant from outside.
// In a declaration it is a variable, and in an assignment it is written.
const hidden = 1;

class Holder {
  static const own = 1;

  String closure(Object? value) {
    const own = 2;
    return (() => switch (value) { own => 'local', _ => 'other' })();
  }
}

// A constant of the library or of the class has the name of the local one.
void hiding() {
  const hidden = 2;
  final closure = () => switch (2) { hidden => 'local', _ => 'other' };
  late final lazy = switch (2) { hidden => 'local', _ => 'other' };
  print([closure(), lazy, Holder().closure(2), Holder().closure(1)]);
}

// The assignment does not run the initializer.
void storing() {
  var y = 1;
  late int x = y;
  final store = () {
    (x, _) = (42, 0);
  };
  y = 2;
  store();
  print([x, y]);
}

void main() {
  hiding();
  storing();
  const k = 1;
  const word = 'word';
  const list = [1, 2];
  final closure = () {
    if ((1, 10) case (k, int x)) print('if $x $k');
    if ({'a': 2} case {'a': k}) print('never');
  };
  closure();

  void local((int, int) pair) {
    switch (pair) {
      case (k, final x) when x > 3:
        print('first ${x + k}');
      case (_, k) || (k, _):
        print('either $k');
      default:
        print('none $k');
    }
  }

  local((1, 10));
  local((7, 1));
  local((1, 2));
  local((3, 3));

  String expression(Object? value) => switch (value) {
    word => 'text $word',
    [k, var k2] => 'list $k $k2',
    list => 'same',
    (k && int n) => 'number $n',
    _ => 'other',
  };
  print([
    expression('word'),
    expression([1, 5]),
    expression(list.toList()),
    expression(1),
    expression(2),
  ]);

  // In two functions, and in an element of a list.
  Iterable<Object> Function() outer() => () sync* {
    yield [if (1 case k) 'element $k'];
    for (final value in [0, 1]) {
      if (value case k) yield 'loop $value';
    }
  };
  print(outer()().toList());

  // The name of a variable of the function, and one that a pattern writes.
  var a = 1;
  var b = 2;
  final declares = () {
    final (a, k) = (10, 20);
    return '$a $k';
  };
  final writes = () {
    (a, b) = (b, a);
    return '$a $b $k';
  };
  print([declares(), writes(), a, b]);

  Future<void> later() async {
    await null;
    if (k case k) print('later $k');
  }

  later();
}
