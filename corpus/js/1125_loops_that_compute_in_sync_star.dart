// Loops that only compute, in `sync*` functions: before the values, between two of
// them, and around a `yield` that every turn reaches. A handler, a `finally`
// and a closure see what the loop wrote.
Iterable<int> cold(int count, int work) sync* {
  var v0 = 1, v1 = 2, v2 = 3, v3 = 4;
  for (var k = 0; k < work; k++) {
    v0 += k;
    v1 += v0;
    v2 += v1;
    v3 += v2;
  }
  yield v3;
  for (var i = 0; i < count; i++) {
    yield i;
  }
  yield v0 + v1;
}

int cleaned = 0;

Iterable<int> turn(int count) sync* {
  for (var i = 0; i < count; i++) {
    try {
      yield i;
    } finally {
      cleaned++;
    }
    if (i.isOdd) continue;
    cleaned += 10;
  }
}

Iterable<int> between(int n) sync* {
  var h = 7;
  for (var round = 0; round < n; round++) {
    yield h;
    for (var j = 0; j < 5; j++) {
      h = (h * 31 + j) & 0xffff;
    }
    yield -h;
  }
}

int check(int x) => x == 13 ? throw StateError('thirteen') : x;

Iterable<int> handled(int n) sync* {
  var h = 0, last = -1;
  try {
    while (h < n) {
      last = h;
      h += check(h) + 1;
    }
    yield h;
  } on StateError {
    yield last;
    yield h;
  } finally {
    yield 1000 + h;
  }
}

Iterable<int> read(int n) sync* {
  var total = 0;
  int now() => total;
  for (var i = 0; i < n; i++) {
    total += i;
    if (now() > 10) break;
  }
  yield now();
  total = 1;
  yield now();
}

/// The parameters have the names of things of JavaScript.
Iterable<int> named(int TypeError, int globalThis, int arguments) sync* {
  var n = TypeError;
  while (n > globalThis) {
    n -= arguments;
    print('at $n');
  }
  yield n;
}

/// The jump leaves the `try` through its `finally`: what follows is not of its
/// `catch`.
Iterable<int> leaves() sync* {
  for (var i = 0;; i++) {
    try {
      yield i;
      if (i == 1) break;
    } catch (e) {
      yield -1;
      return;
    } finally {
      yield 100 + i;
    }
  }
  throw StateError('after the loop');
}

void main() {
  print(cold(3, 100).toList());
  print(cold(0, 0).toList());
  print('${turn(5).toList()} $cleaned');
  print('${turn(5).take(2).toList()} $cleaned');
  print(between(3).toList());
  print(handled(5).toList());
  print(handled(50).toList());
  print(read(9).toList());
  print(named(5, 1, 2).toList());
  final seen = <int>[];
  try {
    leaves().forEach(seen.add);
  } on StateError catch (e) {
    print('$seen ${e.message}');
  }
}
