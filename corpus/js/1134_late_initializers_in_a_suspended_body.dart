// The initializer of a `late` local of an `async` body or of a generator, when it
// is a collection with a loop or a `switch` expression: it runs at the first read,
// which may be in a closure.
Future<int> total(Object v, List<(int, int)> pairs) async {
  late final total = (switch (v) { int n => n, _ => 0 }) + [for (final (a, b) in pairs) a + b].length;
  await null;
  return total;
}

Future<List<int>> inClosure(int n) async {
  late final list = [for (var i = 0; i < n; i++) i];
  final read = () => list;
  await null;
  return read();
}

class A {
  int get v => 5;
}

class B extends A {
  int get v => 6;

  Future<List<int>> withSuper(int n) async {
    late final list = [for (var i = 0; i < n; i++) i + super.v];
    final read = () => list;
    await null;
    return read();
  }

  Stream<int> each(int n) async* {
    late final list = [
      for (var i = 0; i < n; i++) i + super.v,
      switch (n) { int k when k > 1 => k, _ => 0 },
    ];
    yield* Stream.fromIterable(list);
  }
}

Iterable<Object> never(List<String> log) sync* {
  late final list = [for (final x in log) x.length];
  yield log.length;
  log.add('abc');
  yield list;
  log.add('d');
  yield list;
}

void main() async {
  print(await total(3, [(1, 2), (3, 4)]));
  print(await inClosure(3));
  print(await B().withSuper(3));
  print(await B().each(2).toList());
  print(never(['ab']).toList());
}
