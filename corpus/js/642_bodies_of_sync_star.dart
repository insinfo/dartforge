// A `sync*` body suspends at each `yield`, and each iterator of the iterable
// runs it from the start, on its own: with `yield*`, errors in the middle,
// `finally`, jumps, closures and iterators that take turns.
final log = <String>[];

Iterable<int> range(int from, int to) sync* {
  for (var i = from; i < to; i++) {
    yield i;
  }
}

Iterable<int> down(int n) sync* {
  while (n > 0) {
    yield n--;
  }
}

Iterable<int> nothing() sync* {}

Iterable<int> returns(bool early) sync* {
  yield 1;
  if (early) return;
  yield 2;
}

Iterable<int> tree(int depth) sync* {
  if (depth == 0) return;
  yield* tree(depth - 1);
  yield depth;
  yield* tree(depth - 1);
}

Iterable<Object?> mixed() sync* {
  yield* [1, 2];
  yield* const <int>{};
  yield* range(3, 5);
  yield* {'a': 1}.keys;
  yield null;
  yield* nothing();
  yield 'end';
}

Iterable<int> fails(int at) sync* {
  for (var i = 0; ; i++) {
    if (i == at) throw StateError('at $i');
    yield i;
  }
}

Iterable<String> guarded() sync* {
  try {
    yield 'before';
    yield* fails(2).map((x) => 'value $x');
    yield 'never';
  } on ArgumentError {
    yield 'wrong';
  } on StateError catch (e) {
    yield 'caught ${e.message}';
    try {
      throw 'again';
    } catch (e) {
      yield 'inner $e';
    } finally {
      log.add('inner finally');
      yield 'in finally';
    }
  } finally {
    log.add('outer finally');
  }
  yield 'after';
}

Iterable<int> leaves(String how) sync* {
  outer:
  for (var i = 0; i < 4; i++) {
    try {
      yield i;
      for (var j = 10; ; j++) {
        try {
          yield j;
          if (how == 'break' && j == 11) break;
          if (how == 'continue' && j == 11) continue outer;
          if (how == 'break outer' && i == 1) break outer;
          if (how == 'return' && i == 1) return;
          if (how == 'throw' && i == 1) throw how;
          if (j == 12) break;
        } finally {
          log.add('$how $i $j');
        }
      }
      yield 100;
    } finally {
      log.add('$how $i');
    }
  }
  yield -1;
}

Iterable<int> chosen(Object x) sync* {
  switch (x) {
    case int n when n > 1:
      yield n;
      continue text;
    text:
    case String _:
      yield 7;
    case [var a, int b]:
      yield b;
      if (a case final int c) yield c;
    default:
      yield 0;
  }
  yield x is int ? 8 : 9;
}

Iterable<int Function()> closures(int n) sync* {
  for (var i = 0; i < n; i++) {
    yield () => i++;
  }
  var shared = 0;
  yield () => ++shared;
  yield () => shared;
}

Iterable<String> steps() sync* {
  log.add('start');
  yield 'a${log.length}';
  log.add('between');
  yield 'b${log.length}';
  log.add('end');
}

Iterable<T> repeated<T>(T value, {int times = 2, List<T>? more}) sync* {
  do {
    yield value;
  } while (--times > 0);
  yield* more ?? <T>[];
}

class Node {
  Node(this.name, [this.children = const []]);
  final String name;
  final List<Node> children;
  var visits = 0;

  Iterable<String> get names sync* {
    visits++;
    yield name;
    for (final child in children) {
      yield* child.names;
      yield '$name again';
    }
  }

  Iterable<Object?> operator [](int depth) sync* {
    Iterable<Object?> below() sync* {
      for (final child in children) {
        yield* child[depth - 1];
        yield this.visits;
      }
    }

    yield name;
    if (depth > 0) yield* below();
  }
}

class Leaf extends Node {
  Leaf(super.name);
  Iterable<String> get names sync* {
    yield 'leaf';
    yield* super.names;
  }
}

extension on int {
  Iterable<int> get digits sync* {
    if (this > 9) yield* (this ~/ 10).digits;
    yield this % 10;
  }
}

/// An iterable whose iterator cannot be made.
class NoIterator extends Iterable<int> {
  Iterator<int> get iterator => throw UnsupportedError('iterator');
}

/// An iterable whose iterator fails at the second value.
class BadIterator extends Iterable<int> implements Iterator<int> {
  var current = 0;
  Iterator<int> get iterator => this;
  bool moveNext() => ++current < 2 || (throw 'bad $current');
}

Iterable<Object> delegates(Iterable<Object> other) sync* {
  try {
    yield* other;
  } catch (e) {
    yield '$e';
  }
  yield 'on';
}

String all(Iterable<Object?> xs) {
  final values = <Object?>[];
  try {
    for (final x in xs) {
      values.add(x);
      if (values.length > 40) break;
    }
  } catch (e) {
    values.add('! $e');
  }
  final text = '$values $log';
  log.clear();
  return text;
}

void main() {
  print(all(range(0, 5)));
  print(all(range(5, 0)));
  print(all(nothing()));
  print('${all(returns(true))} ${all(returns(false))}');
  print(all(tree(3)));
  print(all(mixed()));
  print(all(fails(3)));
  print(all(guarded()));
  for (final how in ['break', 'continue', 'break outer', 'return', 'throw', '']) {
    print(all(leaves(how)));
  }
  for (final x in [5, 1, 'x', [3, 4], [null, 4], 2.5]) {
    print(all(chosen(x)));
  }
  print([for (final f in closures(3).toList()) f()]);
  final fs = closures(2).toList();
  print([fs[0](), fs[0](), fs[1](), fs[2](), fs[2](), fs[3]()]);
  print(all(repeated('x')));
  print(all(repeated(1, times: 3, more: [2, 3])));
  print(repeated<num>(1) is Iterable<int>);

  // The same iterable twice, and two iterators in turns.
  final twice = down(3);
  print('$twice $twice ${twice.length} ${twice.first} ${twice.last}');
  final a = down(4).iterator, b = down(4).iterator;
  print([a.moveNext(), a.current, b.moveNext(), b.current, a.moveNext(), a.current, b.current]);
  final same = down(4), c = same.iterator, d = same.iterator;
  print([c.moveNext(), c.moveNext(), c.current, d.moveNext(), d.current, c.moveNext(), c.current]);

  // Nothing runs before the first `moveNext`, nor after the end.
  final lazy = steps();
  final it = lazy.iterator;
  print(log);
  print([it.moveNext(), it.current, log.length, it.moveNext(), it.current, log.length]);
  print([it.moveNext(), it.moveNext(), log.length]);
  log.clear();
  final failing = fails(1).iterator;
  print(failing.moveNext());
  try {
    failing.moveNext();
  } on StateError catch (e, s) {
    print('${e.message} ${s.toString().isNotEmpty}');
  }
  print(failing.moveNext());

  final node = Node('a', [Leaf('b'), Node('c', [Node('d')])]);
  print(all(node.names));
  print(all(node[2]));
  print(all(4071.digits));
  print(all(delegates(NoIterator())));
  print(all(delegates(BadIterator())));
  print(all(delegates(fails(2))));
  print(all(range(0, 9).where((x) => x.isEven).skip(1).take(2)));
}
