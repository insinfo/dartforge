// The frame that runs out of stack is the one that throws: a function never goes
// on with the result of a call that did not run.
class Pair {
  final int a;
  final int b;
  final int c;
  Pair(this.a, this.b, this.c);
}

@pragma('vm:never-inline')
Pair leaf(int x, int y) {
  var a = x, b = y;
  for (var i = 0; i < 3; i++) {
    a ^= b * 3;
    b += a & 7;
    a ^= b * 3;
  }
  return Pair(x + 1, y + 1, a);
}

@pragma('vm:never-inline')
Pair middle(int x, int y) {
  final p = leaf(x, y);
  final q = leaf(y, x);
  return p.a > q.b ? p : Pair(q.b, p.b, q.c);
}

int deepest = 0;
int calls = 0;
int wrong = 0;

/// Counts the frames that fit, and then calls [middle] only from the last ones.
int recurse(int n, int from) {
  if (n > deepest) deepest = n;
  if (n >= from) {
    calls++;
    final p = middle(n, n);
    if (p.a != n + 1) wrong++;
  }
  return recurse(n + 1, from) + n;
}

void main() {
  for (var i = 0; i < 4; i++) {
    try {
      recurse(1, i == 0 ? 1 << 40 : deepest - 1 - i);
    } on StackOverflowError {
      print('overflow');
    }
  }
  print(calls > 0);
  print(wrong);
}
