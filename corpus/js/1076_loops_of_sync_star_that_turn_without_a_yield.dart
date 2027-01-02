// diverge-ddc: the DDC goes over the list with the for-of of JavaScript, which does not compare the length (UP18)
// prod-follows-vm: the reference of production is dart2js, which compares the length at each step
// Loops of a `sync*` that may go round without a `yield`, and loops that compute
// between two of them: every way to leave and to come back to one.
Iterable<int> filter(Iterable<int> xs, int every) sync* {
  for (final x in xs) {
    if (x % every == 0) yield x;
  }
}

Iterable<int> flat(List<List<int>> rows) sync* {
  for (var i = 0; i < rows.length; i++) {
    final row = rows[i];
    for (var j = 0; j < row.length; j++) {
      yield row[j] * 10 + i;
    }
  }
}

Iterable<String> jumps(int n) sync* {
  var seen = 0;
  outer:
  for (var i = 0; i < n; i++) {
    if (i == 1) continue;
    for (var j = 0;; j++) {
      seen++;
      if (j > i) continue outer;
      if (i == 4 && j == 2) break outer;
      if (j.isOdd) yield '$i $j $seen';
      if (j == 3) break;
    }
    yield 'after $i $seen';
  }
  yield 'end $seen';
}

Iterable<Object> cases(List<Object> values) sync* {
  var at = 0;
  while (at < values.length) {
    final v = values[at++];
    switch (v) {
      case int n when n > 5:
        yield n;
        at++;
      case String s:
        for (var i = 0; i < s.length; i++) {
          if (i == 1) continue;
          yield s[i];
        }
      case null:
        break;
    }
  }
  yield at;
}

Iterable<int> counting(int n) sync* {
  var last = -1;
  do {
    if (n % 3 == 0) {
      yield n--;
      last = n;
    } else {
      n -= 2;
    }
  } while (n > 0);
  yield last;
  yield n;
}

Iterable<Object> caught(int n) sync* {
  var i = 0, sum = 0;
  try {
    while (true) {
      i++;
      sum += i;
      if (i == n) throw 'at $i';
      if (i.isEven) yield i;
    }
  } catch (e) {
    yield '$e $i $sum';
  } finally {
    for (var k = 0; k < 3; k++) {
      sum += k;
    }
    yield 'finally $sum';
  }
}

Iterable<Object> leaves(int n) sync* {
  var i = 0;
  try {
    while (true) {
      if (++i > n) return;
      if (i == 2) yield i;
    }
  } finally {
    yield 'left at $i';
  }
}

Iterable<int> shared(int n) sync* {
  var total = 0;
  void add(int v) => total += v;
  for (var i = 0; i < n; i++) {
    add(i);
    if (total.isOdd) yield total;
  }
  yield total;
}

Iterable<int Function()> closures(int n) sync* {
  for (var i = 0; i < n; i++) {
    final square = i * i;
    if (i.isOdd) yield () => square + i;
  }
}

Iterable<int> heavy(int n) sync* {
  var h = 7;
  double x = 0.5;
  for (var i = 0; i < n; i++) {
    for (var k = 0; k < 50; k++) {
      h = (h * 31 + k) & 0xffff;
      x = x / 2 + h;
    }
    yield h;
  }
  yield x.round();
}

Iterable<int> tree(List<Object> node, int depth) sync* {
  for (final child in node) {
    if (child is List<Object>) {
      if (depth > 0) yield* tree(child, depth - 1);
    } else if (child is int && child != 3) {
      yield child;
    }
  }
}

class Range {
  final int from, to;
  Range(this.from, this.to);

  Iterable<int> get odd sync* {
    late final int? missing = from > 100 ? 1 : null;
    for (var i = from; i < to; i++) {
      if (missing == null && i.isOdd) yield i;
    }
  }
}

void main() {
  print(filter([6, 1, 2, 9, 3, 4], 3).toList());
  print(filter({1, 2}, 3).toList());
  print(flat([
    [],
    [1, 2],
    [],
    [],
    [3],
    []
  ]).toList());
  print(jumps(7).toList());
  print(cases([1, 7, 8, 'abc', 2, '', 9]).toList());
  for (final n in [1, 2, 3, 9, 10]) {
    print(counting(n).toList());
  }
  print(caught(5).toList());
  print(caught(1).toList());
  print(leaves(1).toList());
  print(leaves(4).toList());
  print(shared(7).toList());
  print([for (final f in closures(6)) f()]);
  print(heavy(3).toList());
  print(tree([
    1,
    [
      2,
      3,
      [4]
    ],
    5
  ], 1)
      .toList());
  print(Range(1, 8).odd.toList());

  final all = jumps(6);
  final one = all.iterator, other = all.iterator;
  final order = <String>[];
  for (var i = 0; i < 4; i++) {
    one.moveNext();
    if (i.isEven) other.moveNext();
    order.add('${one.current}, ${other.current}');
  }
  print(order);

  // A list changed while its values are given. Nothing else ends the loop of the DDC.
  final changing = [1, 2, 3, 4];
  try {
    for (final x in filter(changing, 2)) {
      changing.add(x);
      if (changing.length > 50) break;
    }
  } on ConcurrentModificationError {
    print('changed');
  }
}
