// An `async` body and a generator stop in the middle, and other code runs before they
// go on. What that code writes is among what the body reads afterwards: with a type
// too narrow, a list that is not a JavaScript array is read as one.
import 'dart:async';
import 'dart:collection';

/// Not an array: its elements are not properties of the object.
class Doubled extends ListBase<int> {
  Doubled(this.length);
  @override
  int length;
  @override
  int operator [](int i) => i * 2 + 1;
  @override
  void operator []=(int i, int value) => throw UnsupportedError('fixed');
}

class Holder {
  List<int> items = [1, 2, 3];
  static List<int> shared = [4, 5];
  late List<int> set;
}

int sum(List<int> l) {
  var s = 0;
  for (var i = 0; i < l.length; i++) {
    s += l[i];
  }
  return s;
}

Future<void> pause() async {}

Future<int> variable() async {
  List<int> items = [1, 2, 3];
  void change() => items = Doubled(4);
  final before = items[1] + items.length;
  scheduleMicrotask(change);
  await pause();
  var s = before * 100;
  for (var i = 0; i < items.length; i++) {
    s += items[i];
  }
  return s;
}

Future<int> field(Holder h) async {
  final before = h.items[0];
  scheduleMicrotask(() => h.items = Doubled(3));
  await pause();
  return before * 100 + h.items[2] + h.items.length;
}

Future<int> ofClass() async {
  scheduleMicrotask(() => Holder.shared = Doubled(5));
  final before = Holder.shared.length;
  await pause();
  return before * 100 + Holder.shared[4];
}

Future<int> set(Holder h) async {
  scheduleMicrotask(() => h.set = Doubled(2));
  await pause();
  return h.set[1];
}

Future<String> tested() async {
  Object? value = 'text';
  void change() => value = null;
  scheduleMicrotask(change);
  final read = value;
  if (read is String && value != null) {
    await pause();
    return value == null ? 'null after ${read.length}' : 'kept $value';
  }
  return 'never';
}

Future<int> lateOne() async {
  late List<int> items;
  scheduleMicrotask(() => items = Doubled(6));
  await pause();
  return items[5] + items.length;
}

/// The closure is `async` too, and both write.
Future<List<String>> both() async {
  Object last = 0;
  final log = <String>[];
  Future<void> writer() async {
    for (var i = 0; i < 2; i++) {
      await pause();
      last = i == 0 ? [i] : 'w$i';
      log.add('writes $last');
    }
  }

  final done = writer();
  for (var i = 0; i < 3; i++) {
    log.add('reads $last ${last is int} ${last is String}');
    await null;
    if (last is String) last = 2.5;
  }
  await done;
  log.add('ends $last');
  return log;
}

Future<String> thrown(Future<int> f) async {
  List<int> items = [1];
  var step = 'none';
  try {
    items = Doubled(3);
    step = 'waits';
    await f;
    items = [7, 8];
  } on StateError catch (e) {
    step = '$step ${e.message} ${items[2]}';
    items = [9];
  } finally {
    step = '$step ${items[0]} ${items.length}';
    await pause();
    items = [...items, 1];
  }
  return '$step ${sum(items)}';
}

/// `return` inside a `try` still runs the `finally`, which waits.
Future<Object> returned(List<String> log) async {
  Object value = [1, 2];
  try {
    return value;
  } finally {
    await pause();
    value = 'later';
    log.add('finally $value');
  }
}

/// Canceled at a `yield`, only the `finally` blocks run.
Stream<int> canceled(List<String> log) async* {
  List<int> items = [1, 2];
  try {
    for (var i = 0;; i++) {
      yield items[i];
      items = Doubled(i + 9);
    }
  } finally {
    log.add('canceled with ${items[3]} of ${items.length}');
  }
}

Stream<Object> nested(int depth) async* {
  Object before = 'before $depth';
  yield before;
  if (depth > 0) {
    yield* nested(depth - 1);
    before = depth;
  }
  yield before;
}

/// Each iterator has its own `n` and its own `items`.
Iterable<int> counted(int n, List<int> items) sync* {
  while (n > 0) {
    yield items[n - 1] + items.length;
    n--;
    if (n == 1) items = Doubled(2);
  }
  yield* items.take(1);
}

Iterable<Object> around(List<Object> seen) sync* {
  Object mine = 1;
  void change() => mine = 'changed by ${seen.length}';
  seen.add(change);
  yield mine;
  yield mine;
  try {
    mine = 2.5;
    yield mine;
  } finally {
    seen.add('closed with $mine');
  }
}

FutureOr<int> either(bool now) => now ? 3 : Future.value(4);
Future<int> chained(bool now) async => either(now);
Future<num> checked(dynamic d) async => d;
Iterable<int> checkedItems(dynamic d) sync* {
  yield d;
  yield* d;
}

Future<List<int>> walked(Stream<int> s) async {
  final l = <int>[];
  int? last;
  outer:
  await for (final x in s) {
    for (var i = 0; i < 2; i++) {
      if (x == 2) continue outer;
      if (x == 4) break outer;
    }
    last = x;
    l.add(x);
  }
  return [...l, last ?? -1, await for (final x in Stream.fromIterable(l)) x * 10];
}

Future<void> main() async {
  print(await variable());
  final h = Holder();
  print(await field(h));
  print(await ofClass());
  print(await set(h));
  print(await tested());
  print(await lateOne());
  (await both()).forEach(print);
  print(await thrown(Future.value(1)));
  print(await thrown(Future.error(StateError('bad'))));
  final log = <String>[];
  print(await returned(log));
  print(await canceled(log).take(2).toList());
  print(log);
  print(await nested(2).toList());
  final twice = counted(3, [10, 20, 30]);
  print('${twice.toList()} ${twice.toList()}');
  final seen = <Object>[];
  final it = around(seen).iterator;
  it.moveNext();
  print(it.current);
  (seen.first as void Function())();
  it.moveNext();
  print(it.current);
  while (it.moveNext()) {
    print(it.current);
  }
  print(seen.last);
  print(await chained(true) + await chained(false));
  print(await checked(Future<int>.value(5)));
  try {
    print(await checked('no number'));
  } on TypeError {
    print('not a number');
  }
  print(checkedItems(1).take(1).toList());
  try {
    print(checkedItems('a').toList());
  } on TypeError {
    print('not an item');
  }
  print(await walked(Stream.fromIterable([1, 2, 3, 4, 5])));
}
