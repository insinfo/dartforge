// A statement with an `await for` inside a collection in its test, its
// discriminant or its iterable, and with an `await` in its body: each run of the
// function has its own variables. And `yield*` of an iterable that throws.

Stream<int> count(int n) async* {
  for (var i = 1; i <= n; i++) {
    yield i;
  }
}

Future<int> later(int v) async => v;

Future<String> inIf(int v) async {
  if ([await for (final x in count(1)) x].isNotEmpty) {
    final y = await later(v);
    await later(0);
    return 'if $y';
  } else {
    return 'none';
  }
}

Future<String> inElse(int v) async {
  if ([await for (final x in count(0)) x].isNotEmpty) {
    return 'some';
  } else {
    final y = await later(v);
    await later(0);
    return 'else $y';
  }
}

Future<String> inWhile(int v) async {
  var n = 0;
  final out = <int>[];
  while ([await for (final x in count(3)) x + n].last < 6) {
    final y = await later(v + n);
    await later(0);
    out.add(y);
    n++;
  }
  return 'while $out';
}

Future<String> inDo(int v) async {
  var n = 0;
  final out = <int>[];
  do {
    final y = await later(v + n);
    await later(0);
    out.add(y);
    n++;
  } while ({await for (final x in count(2)) x + n}.contains(3));
  return 'do $out';
}

Future<String> inFor(int v) async {
  final out = <int>[];
  for (var i = 0; [await for (final x in count(2)) x].length > i; i++) {
    final y = await later(v + i);
    await later(0);
    out.add(y);
  }
  return 'for $out';
}

Future<String> inHeader(int v) async {
  final out = <int>[];
  for (var xs = [await for (final x in count(3)) x * v], i = 0;
      i < xs.length;
      i++) {
    final y = await later(xs[i]);
    await later(0);
    out.add(y);
  }
  return 'header $out';
}

Future<String> inForIn(int v) async {
  final out = <int>[];
  for (final x in [await for (final x in count(2)) x * 10]) {
    final y = await later(v + x);
    await later(0);
    out.add(y);
  }
  return 'for in $out';
}

Future<String> inSwitch(int v) async {
  switch ([await for (final x in count(2)) x].length) {
    case 2:
      final y = await later(v);
      await later(0);
      return 'switch $y';
    default:
      return 'default';
  }
}

Future<String> inTry(int v) async {
  if ([await for (final x in count(1)) x].isNotEmpty) {
    try {
      final y = await later(v);
      if (y.isOdd) throw 'odd $y';
      return 'even $y';
    } catch (e) {
      final z = await later(v * 10);
      await later(0);
      return 'caught $e $z';
    } finally {
      await later(0);
    }
  }
  return 'none';
}

Future<String> captured(int v) async {
  final calls = <int Function()>[];
  for (var i = 0; [await for (final x in count(3)) x].length > i; i++) {
    final y = await later(v + i);
    calls.add(() => y * 100 + i);
  }
  return 'captured ${[for (final c in calls) c()]}';
}

class NoIterator extends Iterable<int> {
  @override
  Iterator<int> get iterator => throw 'no iterator';
}

class ThrowsLater extends Iterable<int> {
  @override
  Iterator<int> get iterator => Steps();
}

class Steps implements Iterator<int> {
  @override
  int current = 0;

  @override
  bool moveNext() {
    if (current == 2) throw 'no third';
    current++;
    return true;
  }
}

Iterable<Object> guarded(Iterable<int> xs) sync* {
  try {
    yield 'before';
    yield* xs;
    yield 'after';
  } catch (e) {
    yield 'caught $e';
  } finally {
    yield 'finally';
  }
  yield 'end';
}

Iterable<Object> catchInFinally() sync* {
  try {
    yield 1;
  } finally {
    try {
      yield 2;
      throw 'inner';
    } catch (e) {
      yield e;
    }
  }
}

Iterable<Object> bare(Iterable<int> xs) sync* {
  yield 'a';
  yield* xs;
  yield 'b';
}

Future<void> main() async {
  for (final f in [
    inIf,
    inElse,
    inWhile,
    inDo,
    inFor,
    inHeader,
    inForIn,
    inSwitch,
    inTry,
    captured,
  ]) {
    print(await Future.wait([f(1), f(2), f(3)]));
  }

  print(guarded(NoIterator()).toList());
  print(guarded(ThrowsLater()).toList());
  print(guarded([7]).toList());
  print(catchInFinally().toList());
  for (final xs in [NoIterator(), ThrowsLater()]) {
    final it = bare(xs).iterator;
    for (var i = 0; i < 5; i++) {
      try {
        final more = it.moveNext();
        print('$more ${more ? it.current : '-'}');
      } catch (e) {
        print('thrown $e');
      }
    }
  }
}
