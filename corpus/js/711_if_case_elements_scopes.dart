// ddc-wrong: UP72, dartdevc 3.6.2 lets the else branch of an `if (... case ...)` collection element see the pattern variable, which is null there, so `'else$n'` fails with an unhandled TypeError; dartdevc 3.14.5, the VM and dart2js read the variable outside.
// The else branch of an `if (… case …)` element does not see the variables of
// the pattern: a name there is the variable outside. Each such element (with
// or without `when`) has its own variables, also when two in one collection
// use the same names, and so does each `for` with a pattern.
void main() {
  final n = 5;
  Object o = 'a', p = 3;
  print([if (o case int n) 'if$n' else 'else$n']);
  print([if (p case int n) 'if$n' else 'else$n']);
  print({if (o case int n) 'k$n': n else 'k$n': n});
  print({if (o case int n) n else n + 1});
  // A chain of `else if`, each with its own pattern.
  for (final v in <Object>[1, 'b', 2.5, true]) {
    print([
      if (v case int n) 'int $n'
      else if (v case String n) 'string $n'
      else if (v case double d when d > 2) 'double $d $n'
      else 'other $n'
    ]);
  }
  // A `for` and a spread inside each branch.
  print([
    if (p case int k) for (var i = 0; i < k; i++) i * n else ...[n, n],
  ]);
  print([
    if (o case int k) for (var i = 0; i < k; i++) i else ...[for (var i = 0; i < 2; i++) n + i],
  ]);
  // Two elements with the same pattern variable name in one collection.
  Object a = 1, b = 2;
  print([if (a case int m) m, if (b case int m) m * 10]);
  print({if (a case int m) m: 'x', if (b case int m) m: 'y'});
  print({if (a case int m) m, if (b case int m) m + 100});
  // With `when`, and `for` elements with patterns.
  Object g = 3, h = 'x';
  print([if (g case int n when n > 1) n, if (h case String n when n.isNotEmpty) n]);
  print([if (g case int n when n > 5) n else -1, if (g case int n when n > 1) n * 2]);
  final xs = [(1, 2), (3, 4)], ys = [(5, 6)];
  print([for (var (a, b) in xs) a, for (var (a, b) in ys) b]);
  print([for (final (a, _) in xs) for (final (a, b) in ys) a + b]);
  // The variable outside, written inside the else branch.
  var w = 1;
  print([if (o case int w) w else w = 7]);
  print(w);
  // The element type: the pattern variable's, not the outer variable's.
  final s = 'outer';
  final typed = [if (p case int s) s];
  print(typed is List<int>);
  print(s);
  // The same in an `if` statement, for comparison.
  if (o case int n) {
    print('stmt if $n');
  } else {
    print('stmt else $n');
  }
}
