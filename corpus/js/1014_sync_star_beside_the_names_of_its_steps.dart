// A `sync*` whose values, texts and classes have the names that the generated
// steps use, and whose `finally` throws at every turn of a loop.
class _IterationMarker {
  static List<Object> yieldStar(List<int> values) {
    print('called');
    return [99, values];
  }
}

Iterable<Object> marked() sync* {
  yield _IterationMarker.yieldStar([1, 2]);
  yield* _IterationMarker.yieldStar([3]);
}

Iterable<String> texts(List<String> arguments) sync* {
  yield 'arguments';
  yield* arguments;
  yield 'yield ${arguments.length}';
}

Iterable<int> throwing(int n) sync* {
  for (var i = 0; i < n; i++) {
    try {
      try {
        yield i;
        if (i < 0) return;
      } finally {
        throw 'left $i';
      }
    } catch (e) {
      yield -'$e'.length;
    } finally {
      yield 7;
    }
  }
}

Iterable<int Function()> closures(int n) sync* {
  for (var i = 0; i < n; i++) {
    late final int twice;
    yield () => i * 10;
    twice = i * 2;
    yield () => twice;
  }
}

Iterable<List<int>> lists(int n) sync* {
  while (n > 0) {
    yield [
      for (var i = 0; i < n; i++)
        if (i != 1) i * n
    ];
    n--;
  }
}

Iterable<String> shapes(Iterable<Object?> values) sync* {
  for (final v in values) {
    yield switch (v) {
      int n when n > 1 => 'int $n',
      [final a, ...] => 'list of $a',
      null => 'nothing',
      _ => 'other',
    };
  }
}

void main() {
  for (final v in marked()) {
    print(v);
  }
  print(texts(['a', 'b']).toList());
  print(throwing(3).toList());
  print([for (final f in closures(3)) f()]);
  final all = lists(3);
  print(all.toList());
  print(all.toList());
  final one = all.iterator, other = all.iterator;
  print([one.moveNext(), one.moveNext(), other.moveNext()]);
  print([one.current, other.current]);
  print(shapes([
    1,
    2,
    [3],
    null,
    'x'
  ]).toList());
}
