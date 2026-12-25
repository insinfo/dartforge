// A `switch` expression is written in place, without a function called for
// it, unless a closure in a case could capture a variable of its pattern. Its
// pattern variables then live in the enclosing function: each case must see
// its own values, in order, in loops, recursion, generators and `async` code,
// next to variables of the same name.
import 'dart:async';

final log = <String>[];

T note<T>(String what, T value) {
  log.add(what);
  return value;
}

sealed class Shape {}

class Square extends Shape {
  final int side;
  Square(this.side);
}

class Rect extends Shape {
  final int w, h;
  Rect(this.w, this.h);
}

class Circle extends Shape {
  final int r;
  Circle(this.r);
}

String describe(Shape s) => switch (s) {
      Square(side: var x) when x > 10 => 'big square $x',
      Square(side: var x) => 'square $x',
      Rect(w: var x, h: var y) when x == y => 'square rect $x',
      Rect(w: var x, h: var y) => 'rect $x $y',
      Circle(r: var x) => 'circle $x',
    };

int depth(Object? o) => switch (o) {
      [var first, ...var rest] => 1 + depth(first) + depth(rest),
      (var a, var b) => depth(a) + depth(b),
      _ => 0,
    };

Iterable<String> names(List<Object> items) sync* {
  for (final o in items) {
    yield switch (o) {
      int n when n.isEven => 'even $n',
      int n => 'odd $n',
      String s => 'text $s',
      _ => 'other',
    };
  }
}

Future<int> twice(int n) async => n * 2;

Future<String> later(Object o) async {
  final r = switch (o) {
    int n when await twice(n) > 4 => 'large ${await twice(n)}',
    int n => 'small ${await twice(n)}',
    _ => 'none',
  };
  return '$r ${switch (o) { int n => await twice(n + 1), _ => -1 }}';
}

Stream<String> stream(List<Object> items) async* {
  for (final o in items) {
    yield switch (o) {
      int n when await twice(n) == 4 => 'two',
      int n => 'int $n',
      _ => 'other',
    };
  }
}

int defaults([int v = 0, String s = '']) => v + s.length;

class Holder {
  final Object value;
  final String text;
  Holder(this.value)
      : text = switch (value) {
          int n when n > 0 => 'positive $n',
          int n => 'int $n',
          _ => 'other',
        };
}

final topLevel = switch (DateTime(2000).year) {
  2000 && var y => 'year $y',
  _ => 'other',
};

Future<void> main() async {
  print(describe(Square(12)));
  print(describe(Square(2)));
  print(describe(Rect(3, 3)));
  print(describe(Rect(3, 4)));
  print(describe(Circle(1)));
  // The same variable names in every iteration: no value of a previous
  // iteration shows.
  final shapes = [Square(1), Rect(2, 3), Circle(4), Rect(5, 5), Square(20)];
  for (final s in shapes) {
    print(describe(s));
  }
  // Recursion through the case bodies.
  print(depth([
    [1, 2],
    (3, [4]),
    5
  ]));
  print(names([1, 2, 'a', 3.5]).join(', '));
  print(await later(1));
  print(await later(3));
  print(await later('x'));
  print(await stream([2, 3, 'y']).join(', '));
  // Evaluation order: the value once, then the cases in order, and the body
  // of the case that matched only.
  final r = switch (note('value', 3)) {
    int n when note('guard 1', n > 5) => note('body 1', n),
    int n when note('guard 2', n > 1) => note('body 2', n * 10),
    _ => note('body 3', 0),
  };
  print('$r $log');
  log.clear();
  // A variable of the same name declared after the expression, in the same
  // block, and one declared before it in an enclosing block.
  var x = 'outer';
  {
    final v = switch (7) {
      int x when x > 1 => x * 2,
      _ => 0,
    };
    var x = 10;
    print('$v $x');
  }
  print(x);
  // Nested switch expressions with the same names.
  for (final pair in [(1, 2), (3, 3), (4, 0)]) {
    print(switch (pair) {
      (var a, var b) when a == b => 'same ${switch (a) {
          var a when a > 2 => 'big $a',
          var a => 'small $a',
        }}',
      (var a, var b) => 'pair ${switch (b) {
          0 => 'zero',
          var b => '$a-$b',
        }}',
    });
  }
  // In positions that may not run: the right side of `&&`, `??`, a
  // conditional.
  bool flag = false;
  print(flag && switch (note('skipped', 1)) { 1 => true, _ => false });
  int? maybe = 4;
  print(maybe ?? switch (note('skipped', 2)) { var n => n });
  print(flag ? switch (note('skipped', 3)) { var n => n } : 'no');
  print(log);
  // Parameter defaults can not hold one (not constant), but arguments can.
  print(defaults(switch ('ab') { String s => s.length }, 'xyz'));
  print(Holder(5).text);
  print(Holder(-5).text);
  print(Holder('?').text);
  print(topLevel);
  // A closure in a case captures the variable of its own iteration.
  final closures = <String Function()>[];
  for (var i = 0; i < 3; i++) {
    closures.add(switch (i) {
      0 => () => 'zero',
      var n => () => 'n=$n',
    });
  }
  print(closures.map((f) => f()).join(', '));
  // A closure in a guard.
  for (final v in [1, 2]) {
    print(switch (v) {
      var n when [n].any((e) => e > 1) => 'any $n',
      var n => 'none $n',
    });
  }
  // A value that throws, a guard that throws: the expression stops there.
  try {
    print(switch (note('thrown', <int>[])) {
      [var a] => a,
      var l when l.first > 0 => 1,
      _ => 2,
    });
  } on StateError catch (e) {
    print('caught ${e.message} $log');
  }
  log.clear();
  // Inside a cascade, string interpolation and a collection.
  final buffer = StringBuffer()
    ..write(switch (1) { 1 => 'one', _ => 'other' })
    ..write(switch (2) { var n when n > 1 => ' two', _ => '' });
  print(buffer);
  print([
    for (var i = 0; i < 4; i++)
      if (switch (i) { var n when n.isOdd => true, _ => false })
        switch (i) { 1 => 'one', var n => 'odd $n' }
  ]);
  // In a loop condition and update.
  var n = 0;
  for (var i = 0; switch (i) { var k when k < 3 => true, _ => false }; i = switch (i) { var k => k + 1 }) {
    n += i;
  }
  print(n);
  // In `try`/`finally`, with a return from the case body.
  print(inTry(1));
  print(inTry(2));
  // A zone callback and a future between the cases do not mix variables.
  final results = await Future.wait([
    for (final v in [1, 2, 3]) later(v),
  ]);
  print(results);
  await runZoned(() async {
    print(await later(5));
  });
}

String inTry(int v) {
  try {
    return switch (v) {
      1 => 'one',
      var n => throw StateError('n $n'),
    };
  } on StateError catch (e) {
    return 'caught ${e.message}';
  } finally {
    log.add('finally $v');
  }
}
