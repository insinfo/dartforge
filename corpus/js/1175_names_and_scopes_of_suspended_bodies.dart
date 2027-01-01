// ddc-wrong: UP05, a closure made in a turn of a loop reads the variables of the last turn; the VM and dart2js are right.
// The variables of a body that is suspended, when names repeat, a closure keeps
// one for each turn, or a value comes only later: in `sync*` and in `async`.
Iterable<String> turns() sync* {
  final kept = <int Function()>[];
  for (var i = 0; i < 3; i++) {
    final twice = i * 2;
    kept.add(() => i * 10 + twice);
    yield 'turn $i';
  }
  for (final f in kept) yield '${f()}';
}

Future<List<int>> turnsLater() async {
  final kept = <int Function()>[];
  for (var i = 0; i < 3; i++) {
    final twice = i * 2;
    await null;
    kept.add(() => i++ * 10 + twice);
  }
  return [for (final f in kept) f(), for (final f in kept) f()];
}

Iterable<String> siblings(int n) sync* {
  {
    final x = 'first';
    yield x;
  }
  {
    var x = 1;
    for (; x < n; x++) {
      if (x.isEven) yield '$x';
    }
  }
  if (n > 1) {
    final x = [n];
    yield '$x';
  } else {
    final x = 2.5;
    yield '$x';
  }
}

Future<String> siblingsLater(int n) async {
  final out = StringBuffer();
  {
    final x = 'first';
    await null;
    out.write(x);
  }
  {
    var x = 1;
    await null;
    out.write(x += n);
  }
  return '$out';
}

Iterable<String> shadowed(int n) sync* {
  final outer = n;
  for (final m in [1, 2]) {
    final n = 'inner $m';
    yield n;
    {
      final m = n.length;
      yield '$m';
    }
  }
  n++;
  yield '$n $outer';
}

Future<String> shadowedLater(int n) async {
  final outer = n;
  await null;
  if (outer > 0) {
    final n = 'inner';
    await null;
    return '$n $outer';
  }
  return '$n';
}

Iterable<String> chosen(Iterable<int> kinds) sync* {
  for (final kind in kinds) {
    switch (kind) {
      case 0:
        final x = 'zero';
        yield x;
      case 1:
        var x = 0;
        for (var k = 0; k < 5; k++) {
          x = x + k;
        }
        yield '$x';
      default:
        late final int x;
        yield 'before';
        x = kind;
        yield '$x';
    }
  }
}

Future<String> chosenLater(int kind) async {
  switch (kind) {
    case 0:
      final x = 'zero';
      await null;
      return x;
    default:
      int x;
      await null;
      x = kind;
      return '$x';
  }
}

Iterable<String> valuesThatComeLater(int n) sync* {
  int? none;
  int later;
  late int checked;
  String read() {
    try {
      return '$checked';
    } catch (_) {
      return 'not yet';
    }
  }

  yield '$none ${read()}';
  for (var i = 0; i < n; i++) {
    if (i == 2) none = i;
    if (i == 3) none = null;
    if (i > 0) yield '$i $none';
  }
  later = n;
  checked = later + 1;
  yield '$later ${read()}';
  double zero = -0.0, nan = double.nan, all = double.infinity;
  for (var i = 0; i < 4; i++) {
    zero = zero * 1;
    nan = nan + 1;
    all = all + i;
    if (i == 2) yield '${zero.isNegative} ${nan.isNaN} ${all.isInfinite}';
  }
  yield '${zero.isNegative} ${nan.isNaN} ${all.isInfinite}';
}

Future<void> main() async {
  print(turns().toList());
  print(await turnsLater());
  print(siblings(5).toList());
  print(siblings(1).toList());
  print(await siblingsLater(4));
  final twice = shadowed(7);
  print(twice.toList());
  print(twice.toList());
  print(await shadowedLater(3));
  print(chosen([0, 1, 2, 0]).toList());
  print('${await chosenLater(0)} ${await chosenLater(9)}');
  print(valuesThatComeLater(5).toList());
}
