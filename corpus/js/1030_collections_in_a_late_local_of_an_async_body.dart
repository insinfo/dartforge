// The initializer of a `late` local has no `await`, runs at the first read and
// may run in a closure: a collection with a loop or a `switch` expression in
// it is no part of the body that waits around it.
Future<T> later<T>(T value) async => value;

Future<void> inAsync(int n) async {
  await later(0);
  late final list = [for (var i = 0; i < n; i++) i];
  late final map = {for (final x in list) x: '<$x>'};
  late final set = {if (n > 1) ...list, 9};
  late final name =
      switch (n) { 0 => 'none', 1 => 'one', _ => 'many ${list.length}' };
  int count() => list.length + map.length;
  print(count());
  print(await later(map));
  print(await later(set));
  print([for (final x in list) await later('$name $x')]);
}

Future<void> withClosures() async {
  late final steps = [
    for (var i = 0; i < 3; i++)
      () async => [for (var j = 0; j < i; j++) await later(i * 10 + j)]
  ];
  for (final step in steps) {
    print(await step());
  }
}

Stream<int> inAsyncStar() async* {
  late final list = [for (var i = 0; i < 3; i++) i * i];
  for (final x in list) {
    yield await later(x);
  }
  yield* Stream.fromIterable(list);
}

Iterable<int> inSyncStar() sync* {
  late final list = [for (var i = 0; i < 3; i++) i + 5];
  yield* list;
  yield list.first;
}

class Source {
  final int factor;
  Source(this.factor);

  Future<List<int>> values() async {
    late final list = [for (var i = 0; i < 3; i++) i * factor];
    await later(0);
    return list;
  }
}

Future<void> main() async {
  await inAsync(0);
  await inAsync(3);
  await withClosures();
  print(await inAsyncStar().toList());
  print(inSyncStar().toList());
  print(await Source(4).values());
}
