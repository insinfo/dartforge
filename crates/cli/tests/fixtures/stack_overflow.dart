// Recursion without end, caught as a `StackOverflowError`: far from the call that
// has no stack left, in the frame that made it, in every frame, and through the
// code of the SDK. No call that did not run gives a value, each `finally` runs once
// for its frame, and the program goes on.
class Pair {
  final int a;
  final int b;
  Pair(this.a, this.b);
}

/// Neither [leaf] nor [middle] throws anything itself.
@pragma('vm:never-inline')
Pair leaf(int x, int y) {
  var a = x, b = y;
  for (var i = 0; i < 3; i++) {
    a ^= b * 3;
    b += a & 7;
  }
  return Pair(x + 1, a);
}

@pragma('vm:never-inline')
Pair middle(int x) {
  final p = leaf(x, x);
  final q = leaf(x, p.b);
  return p.a == q.a ? p : q;
}

int depth = 0;
int wrong = 0;
int entered = 0;
int left = 0;

int forever(int n) {
  depth = n;
  return forever(n + 1) + 1;
}

/// Catches right around the call to a function that cannot throw.
int besideLeaf(int n) {
  try {
    if (middle(n).a != n + 1) wrong++;
  } on StackOverflowError {
    left++;
  }
  return besideLeaf(n + 1) + n;
}

int everyFrame(int n) {
  try {
    return everyFrame(n + 1) + 1;
  } on StackOverflowError {
    return 0;
  }
}

int withFinally(int n) {
  entered++;
  try {
    return withFinally(n + 1) + 1;
  } finally {
    left++;
  }
}

int rethrown(int n) {
  entered++;
  try {
    return rethrown(n + 1) + 1;
  } on StackOverflowError {
    left++;
    rethrow;
  }
}

int even(int n) => odd(n + 1) + 1;
int odd(int n) => even(n + 1) + 1;

abstract class Shape {
  int area(int n);
}

class Square implements Shape {
  late Shape other;
  int area(int n) => other.area(n + 1) + 1;
}

class Circle implements Shape {
  late Shape other;
  int area(int n) => other.area(n + 1) + 1;
}

class Loop {
  int get length => length + 1;
  Loop operator +(Loop other) => (this + other) + other;
  String toString() => 'Loop $this';
  dynamic noSuchMethod(Invocation i) => (this as dynamic).missing(1);
}

class Nested {
  final Nested inner;
  Nested() : inner = Nested();
}

int sorted(int n) {
  final list = [3, 1, 2];
  list.sort((a, b) => sorted(n + 1) + a - b);
  return list.first;
}

int inMap(int n) => <int, int>{}.putIfAbsent(n, () => inMap(n + 1) + 1);

void check(String name, Object? Function() body) {
  try {
    body();
    print('$name: no error');
  } on StackOverflowError catch (e) {
    print('$name: ${e.runtimeType}');
  }
  // What the program allocates and calls afterwards is right.
  final text = [for (var i = 0; i < 100; i++) '$i'].join();
  if (text.length != 190 || middle(7).a != 8) print('$name: broken');
}

void main() {
  for (var i = 0; i < 3; i++) {
    check('far', () => forever(0));
    print(depth > 100);
    check('beside', () => besideLeaf(0));
    check('mutual', () => even(0));
  }
  print('wrong: $wrong');
  print(everyFrame(0) > 100);

  entered = left = 0;
  check('finally', () => withFinally(0));
  print(entered > 100 && entered == left);
  entered = left = 0;
  check('rethrow', () => rethrown(0));
  print(entered > 100 && entered == left);

  final square = Square(), circle = Circle();
  square.other = circle;
  circle.other = square;
  check('interface', () => square.area(0));
  late int Function(int) closure;
  closure = (n) => closure(n + 1) + 1;
  check('closure', () => closure(0));
  check('getter', () => Loop().length);
  check('operator', () => Loop() + Loop());
  check('toString', () => '${Loop()}');
  check('noSuchMethod', () => (Loop() as dynamic).missing(1));
  check('constructor', () => Nested());
  check('sort', () => sorted(0));
  check('putIfAbsent', () => inMap(0));
  print('end');
}
