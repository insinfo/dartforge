// sdk-wrong: UP64, patterns feature specification, "Scope": only "a guard" may not "contain an assignment to a variable defined in the case that owns that guard"; the body of a `switch` expression case may assign one, as the body of a `case` of a `switch` statement may. The front end refuses every assignment in the body (VM, dart2js and dartdevc, 3.6.2 and 3.14.5), with the message of the guard; `dart analyze` accepts the program.
// A variable of a `switch` expression case written in its body: without a
// closure, inside a closure (each evaluation has its own variable), and after
// a closure that captures it was created (the closure sees the new value).
// The expected output was checked with the same program written with
// `switch` statements, whose case bodies the front end lets assign: the VM
// 3.6.2 and 3.14.5 print it.
void main() {
  // No closure.
  final a = switch (1) { var n => n++ };
  final b = switch (2) { var n => (n += 3) * n };
  print('$a $b');

  // Inside a closure: each iteration keeps and changes its own variable.
  final counters = <int Function()>[];
  for (var i = 0; i < 3; i++) {
    counters.add(switch (i) {
      var n => () {
          n++;
          return n;
        },
    });
  }
  print([for (final c in counters) c(), for (final c in counters) c()]);

  // Written after the closure was created: the closure reads the new value.
  final after = <int Function()>[];
  for (var i = 0; i < 2; i++) {
    after.add(switch (i) {
      var n => ((int Function() f) {
          n = n + 10;
          return f;
        })(() => n),
    });
  }
  print(after.map((f) => f()).toList());

  // Written by the closure, read by the body afterwards.
  for (var i = 0; i < 2; i++) {
    final r = switch (i) {
      var n => (() => n += 5)() + n,
    };
    print('shared $r');
  }
}
