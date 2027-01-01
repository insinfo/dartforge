// A collection with a loop of its own in the header of a `for`, in a class
// (strict code: a name without a declaration is an error) and in a function,
// where nothing in the collection waits and where something does.
Future<T> later<T>(T value) async => value;

class Source {
  Iterable<int> values() sync* {
    for (var rows = [
      for (var inner = 0; inner < 2; inner++) [if (inner > 0) inner]
    ];;) {
      yield rows.last.single;
      break;
    }
  }

  Future<int> after() async {
    for (var rows = [
      for (var inner = 0; inner < 2; inner++) [if (inner > 0) inner]
    ];;) {
      return await later(rows.last.single);
    }
  }

  Future<int> inside() async {
    for (var rows = [
      for (var inner = 0; inner < 2; inner++) [if (inner > 0) await later(inner)]
    ];;) {
      return await later(rows.last.single);
    }
  }

  Stream<int> events() async* {
    for (var rows = {
      for (var inner = 0; inner < 3; inner++) inner: await later(inner * 2)
    },
            n = 0;
        n < 3;
        n++) {
      yield rows[n]!;
    }
  }
}

Future<List<int>> closures() async {
  final out = <int Function()>[];
  for (var rows = [for (var k = 0; k < 2; k++) () => k], n = 0; n < 2; n++) {
    out.add(rows[n]);
    await later(0);
  }
  return [for (final f in out) f()];
}

Future<List<String>> perTurn() async {
  final out = <String>[];
  for (var i = 0; i < 3; i++) {
    final row = [
      for (final y in [1, 2]) y + i
    ];
    final name = switch (i) { 0 => 'zero', 1 => 'one', _ => 'more than ${i - 1}' };
    out.add('$name ${await later(row)}');
  }
  return out;
}

Future<List<int>> kept() async {
  final read = <int Function()>[];
  for (var i = 0; i < 3; i++) {
    final row = [
      for (final y in [1, 2]) () => y + i
    ];
    read.add(row.last);
    await later(i);
  }
  return [for (final f in read) f()];
}

Future<void> main() async {
  print(Source().values().toList());
  print(await Source().after());
  print(await Source().inside());
  print(await Source().events().toList());
  print(await closures());
  print(await perTurn());
  print(await kept());
}
