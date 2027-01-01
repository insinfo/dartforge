// Each iteration of a `for` has its own variables, those of a pattern too, and the closures of the initializer capture those of the first.
void elements() {
  print([
    for (var i = 0, first = () => i; i < 3; i++)
      if (++i > 0) first()
  ]);
  print([for (var i = 0, first = () => i; i < 3; i++) first()]);
  print([for (var i = 0, inc = () => i++; i < 3; i++) inc()]);
  print({
    for (var i = 0, first = () => i; i < 3; i++)
      if (++i > 0) first()
  });
  print({
    for (var i = 0, first = () => i; i < 3; i++)
      if (++i > 0) i: first()
  });
  print([
    for (var i = 0, first = () => i; i < 4; i++)
      for (var j = 0, sj = () => j; j < 2; j++)
        if (++i > 0 && ++j > 0) '${first()}${sj()}'
  ]);
  print(
      [for (var i = 0, k = (() => i, () => i++); i < 3; i++) k.$2() + k.$1()]);
  final fs = [for (var i = 0; i < 3; i++) () => i];
  print(fs.map((f) => f()).toList());
  final fs2 = [for (var i = 0, g = () => i; i < 3; i++) (() => i, g)];
  print(fs2.map((f) => '${f.$1()}${f.$2()}').toList());
  int i = 0;
  print([for (i = 0; i < 3; i++) i]);
  final f3 = [for (i = 0; i < 3; i++) () => i];
  print(f3.map((f) => f()).toList());
  print([for (var i = 0, first = () => i; first() < 2 && i < 3; i++) i]);
  var log = [];
  for (var i = 0, first = () => i; i < 3; i++) {
    ++i;
    log.add(first());
  }
  print(log);
  print(
      [for (var (a, b) = (0, 3); a < b; a++) () => a].map((f) => f()).toList());
  print([
    for (final x in [1, 2]) () => x
  ].map((f) => f()).toList());
}

void patterns() {
  final a = <int Function()>[];
  for (var (i, j) = (0, 3); i < j; i++) a.add(() => i);
  print(a.map((f) => f()).toList());
  final b = <int Function()>[];
  for (var (i, g) = (0, 3); i < g; i++) {
    b.add(() => i);
    if (i == 1) continue;
  }
  print(b.map((f) => f()).toList());
  print(
      [for (var (i, j) = (0, 3); i < j; i++) () => i].map((f) => f()).toList());
  print(
      {for (var (i, j) = (0, 3); i < j; i++) () => i}.map((f) => f()).toList());
  print({for (var (i, j) = (0, 3); i < j; i++) i: () => i}
      .values
      .map((f) => f())
      .toList());
  print([
    for (var [i, j] = [0, 3]; i < j; i++) () => i * j
  ].map((f) => f()).toList());
}

Future<int> al(int v) async => v;
Future<void> waiting() async {
  print([
    for (var i = 0, first = () => i; i < 3; i++)
      if (++i > 0) await al(first())
  ]);
  print([
    for (var i = 0, first = () => i; i < await al(3); i++)
      if (++i > 0) first()
  ]);
  final fs = [for (var i = 0; i < 3; i++) (await al(i), () => i)];
  print(fs.map((f) => '${f.$1}${f.$2()}').toList());
  print({
    for (var i = 0, first = () => i; i < 3; i++)
      if (++i > 0) await al(i): first()
  });
  var log = [];
  for (var i = 0, first = () => i; i < 3; i++) {
    ++i;
    log.add(await al(first()));
  }
  print(log);
  Stream<int> st() async* {
    yield* Stream.fromIterable([
      for (var i = 0, f = () => i; i < 3; i++)
        if (++i > 0) f()
    ]);
  }

  print(await st().toList());
  Iterable<int> g() sync* {
    for (var i = 0, f = () => i; i < 3; i++) {
      ++i;
      yield f();
    }
    yield* [
      for (var i = 0, f = () => i; i < 3; i++)
        if (++i > 0) f()
    ];
  }

  print(g().toList());
}

Future<void> main() async {
  elements();
  patterns();
  await waiting();
}
