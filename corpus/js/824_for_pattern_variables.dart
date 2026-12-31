// ddc-wrong: dartdevc 3.6.2 writes a label away from its loop when a closure in the `for` initializer captures the variable, and the module does not load (UP112); the VM and dart2js are right.
// Each iteration of a `for` has variables of its own, also when a pattern declares them: in
// statements and in list, set and map literals, in async code and generators, with closures that
// write the variable, two loops in one block and labels.
List<Object?> run(Iterable<Object? Function()> f) => [for (final x in f) x()];

void statements() {
  final f = <Object? Function()>[];
  for (var (i,) = (0,); i < 3; i++) {
    f.add(() => i);
  }
  for (var (i, b) = (0, 10); i < 3; i++, b += 10) {
    f.add(() => (i, b));
  }
  for (var [k] = [1]; k <= 3; k++) {
    f.add(() => k += 100);
  }
  for (var {'x': x} = {'x': 1}; x < 3; x++) {
    if (x == 2) continue;
    f.add(() => x);
  }
  for (var (n: n) = (n: 1); n < 4; n++) {
    f.add(() => n);
    n++;
  }
  for (final (p, q) = (0, [0]); q[0] < 2; q[0]++) {
    f.add(() => (p, q[0]));
  }
  for (var (i,) = (0,); f.length < 16; i++) {
    int g() => i;
    f.add(g);
  }
  print(run(f));
  print(run(f));
}

void conditions() {
  final f = <Object? Function()>[];
  bool keep(Object? Function() g, bool r) {
    f.add(g);
    return r;
  }

  for (var (i,) = (0,); keep(() => i, i < 2); keep(() => i, true), i++) {
    f.add(() => ('body', i));
  }
  print(run(f));
}

void literals() {
  print(run([for (var (i,) = (0,); i < 3; i++) () => i]));
  print(run({for (var (i, j) = (0, 1); i < 3; i++, j *= 2) () => (i, j)}));
  print(run({for (var (i, j) = (0, 1); i < 3; i++, j *= 2) i: () => (i, j)}.values));
  print(run([
    for (var (i,) = (0,); i < 3; i++)
      for (var [j] = [i]; j < 3; j++)
        if (j != 1) () => (i, j)
  ]));
  print(run([for (var (i,) in [(1,), (2,)]) () => i += 5]));
  final c = [
    for (var (i,) = (0,); i < 2; i++) ...[() => i, () => i += 10]
  ];
  print(run(c));
  print(run(c));
}

void ownInitializers() {
  final f = <Object? Function()>[];
  for (var i = 0, r = () => i; i < 2; i++) {
    f.add(r);
    f.add(() => i);
  }
  print(run(f));
  print([for (var i = 0, r = () => i; i < 1; i++) (() { i = 42; return r(); })()]);
  print({for (var i = 0, r = () => i; i < 1; i++) (() { i = 42; return r(); })(): r()});
}

Future<void> waiting() async {
  final f = <Object? Function()>[];
  for (var (i,) = (0,); i < 3; i++) {
    await null;
    f.add(() => i);
    await null;
  }
  for (var (i, j) = await Future.value((0, 5));
      i < await Future.value(3);
      i++, j += await Future.value(2)) {
    f.add(() => (i, j));
  }
  f.addAll([for (var (i,) = (0,); i < await Future.value(3); i++) () => i]);
  f.addAll([await for (var (i,) in Stream.fromIterable([(1,), (2,)])) () => i += 3]);
  print(run(f));
  print(run(f));
}

Iterable<Object? Function()> generator() sync* {
  for (var (i,) = (0,); i < 3; i++) {
    yield () => i;
    yield () => i += 10;
  }
}

Stream<Object? Function()> stream() async* {
  for (var (i,) = (0,); i < 3; i++) {
    yield () => i;
    yield () => i += 10;
  }
}

Future<void> labels() async {
  final f = <Object? Function()>[];
  outer:
  for (var i = 0, last = () => i; i < 3; i++) {
    for (var (z,) = (i,); z < 3; z++) {
      if (z == 2) continue outer;
      f.add(() => (i, z, last()));
    }
  }
  outer:
  await for (final x in Stream.fromIterable([1, 2, 3, 4])) {
    for (var (i,) = (0,); i < 3; i++) {
      if (x == 2) continue outer;
      if (x == 4) break outer;
      f.add(() => (x, i));
    }
  }
  print(run(f));
}

Future<void> main() async {
  statements();
  conditions();
  literals();
  ownInitializers();
  await waiting();
  final s = generator().toList();
  print(run(s));
  print(run(s));
  final t = await stream().toList();
  print(run(t));
  print(run(t));
  await labels();
}
