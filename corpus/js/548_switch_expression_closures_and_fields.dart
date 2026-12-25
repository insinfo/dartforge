// A `switch` expression written in place (without a function of its own):
// closures that capture a variable of a case, in loops, generators and
// `async` bodies; cases whose closure shares a variable that a pattern
// assignment writes; and the expression in the initializers of fields, of a
// constructor argument and of top-level variables; a `late` local whose
// initializer is evaluated again while it runs.
import 'dart:async';

final log = <String>[];

T note<T>(String what, T value) {
  log.add(what);
  return value;
}

class Box {
  int value;
  Box(this.value);
}

Future<int> twice(int n) async => n * 2;

// The initializer of a `late` local runs at its first read, and here one
// evaluation starts another before it ends: each has its own value and
// variables. (In a synchronous function: in an `async` one dartdevc 3.6.2
// keeps one variable for all the iterations, UP74, case 712.)
void lateReentry() {
  final lates = <int Function()>[];
  for (var i = 0; i < 2; i++) {
    late int g = switch (i) {
      int n => (n == 1 ? lates[0]() : 0) + n * 10,
    };
    lates.add(() => g);
  }
  print('${lates[1]()} ${lates[0]()}');
  final guarded = <int Function()>[];
  for (var i = 0; i < 2; i++) {
    late int g = switch (i) {
      int n when n == 1 && guarded[0]() < 0 => -1,
      int n => n * 10,
    };
    guarded.add(() => g);
  }
  print('${guarded[1]()} ${guarded[0]()}');
}

// Fields and top-level variables: no function body holds the expression.
final topLevel = switch (note('top', 3)) {
  int n when n.isOdd => 'odd top $n',
  _ => 'even top',
};

class Fields {
  static final shared = switch (note('static', [1, 2])) {
    [var a, var b] => a + b,
    _ => 0,
  };
  final Object source;
  final String plain = switch (note('field', 4)) {
    4 => 'four',
    _ => 'other',
  };
  late final String lazy = switch (source) {
    int n when n > 0 => 'positive $n',
    String s => 'text $s',
    _ => 'other',
  };
  final String Function() later;
  Fields(this.source)
      : later = switch (source) {
          int n => () => 'later $n',
          _ => () => 'later none',
        };
}

class Base {
  final String label;
  Base(this.label);
}

class Derived extends Base {
  Derived(Object o)
      : super(switch (o) {
          (int a, int b) when a < b => 'ascending $a $b',
          (var a, var b) => 'pair $a $b',
          _ => 'other',
        });
}

Iterable<String Function()> generated(List<int> items) sync* {
  for (final i in items) {
    yield switch (i) {
      var n when n.isEven => () => 'even $n',
      var n => () => 'odd $n',
    };
  }
}

Future<List<String Function()>> collected(List<int> items) async {
  final out = <String Function()>[];
  for (final i in items) {
    out.add(switch (i) {
      var n when await twice(n) > 2 => () => 'big $n',
      var n => () => 'small $n',
    });
    await null;
  }
  return out;
}

Stream<String Function()> streamed(List<int> items) async* {
  for (final i in items) {
    yield switch (i) {
      var n when await twice(n) == 4 => () => 'two $n',
      var n => () => 'n $n',
    };
  }
}

void main() async {
  // One closure per iteration, each with the value of its own iteration.
  final fs = <String Function()>[];
  for (var i = 0; i < 3; i++) {
    fs.add(switch (i) {
      0 => () => 'zero',
      var n => () => 'n=$n',
    });
  }
  print(fs.map((f) => f()).join(' '));

  // A closure created in the guard, called after the loop.
  final guards = <int Function()>[];
  for (final v in [1, 2, 3]) {
    print(switch (v) {
      var n when (guards..add(() => n * 100)).length > 1 && n.isOdd => 'odd $n',
      var n => 'other $n',
    });
  }
  print(guards.map((g) => g()).toList());

  // A closure in a nested expression names the variables of both.
  final nested = <String Function()>[];
  for (final pair in [(1, 2), (3, 4)]) {
    nested.add(switch (pair) {
      (var a, var b) => switch (b) {
          var c when c > 2 => () => 'big $a $c',
          var c => () => 'small $a $c',
        },
    });
  }
  print(nested.map((f) => f()).join(', '));

  // A pattern assignment writes the variable: a closure and the rest of its
  // case share it, and each iteration has its own. (The other assignments
  // are in case 549: the official front end refuses them, UP64.)
  final counters = <int Function()>[];
  for (var i = 0; i < 3; i++) {
    counters.add(switch (i) {
      var n => () {
          (n, _) = (n + 10, 0);
          return n;
        },
    });
  }
  print([for (final c in counters) c(), for (final c in counters) c()]);
  for (var i = 0; i < 2; i++) {
    final r = switch (i) {
      var n => (() {
            (n, _) = (n + 5, 0);
            return n;
          })() +
          n,
    };
    print('shared $r');
  }

  // A variable of the same name declared inside the closure.
  final shadow = <int Function()>[];
  for (var i = 0; i < 2; i++) {
    shadow.add(switch (i) {
      var x => () {
          var y = x;
          {
            var x = y + 100;
            return x;
          }
        },
    });
  }
  print(shadow.map((f) => f()).toList());

  // An object captured: the closure sees the object, its changes included.
  final boxes = <int Function()>[];
  for (var i = 0; i < 2; i++) {
    final box = Box(i);
    boxes.add(switch (box) {
      Box(value: var v) && var b => () => b.value * 10 + v,
    });
    box.value = 9;
  }
  print(boxes.map((f) => f()).toList());

  // Generators and `async` bodies.
  print(generated([1, 2, 3]).map((f) => f()).join(' '));
  print((await collected([1, 2])).map((f) => f()).join(' '));
  print(await streamed([1, 2, 3]).map((f) => f()).join(' '));

  lateReentry();

  // Evaluation order with closures: the value, then each guard in order;
  // the closure of the body runs only when called.
  final ordered = switch (note('value', 5)) {
    var n when note('guard 1 $n', n > 9) => () => note('body 1', n),
    var n when note('guard 2 $n', n > 1) => () => note('body 2', n),
    _ => () => note('body 3', 0),
  };
  log.add('built');
  print('${ordered()} $log');
  log.clear();

  // Fields, a constructor argument and top-level variables.
  print(topLevel);
  print(Fields.shared);
  final f1 = Fields(3), f2 = Fields('x');
  print('${f1.plain} ${f1.lazy} ${f1.later()} ${f2.lazy} ${f2.later()}');
  print(Derived((1, 2)).label);
  print(Derived((2, 1)).label);
  print(Derived(0).label);
  print(log);
}
