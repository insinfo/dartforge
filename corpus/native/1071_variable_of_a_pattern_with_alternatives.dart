// `case p1 || p2`: both alternatives give value to the same variables. A closure and the body
// share each one, whichever alternative matched.

String writtenByClosure(Object o) {
  if (o case [int b] || (int b,)) {
    void up() => b += 10;
    up();
    return '$b';
  }
  return 'none';
}

String writtenByBody(Object o) {
  if (o case [int b] || (int b,)) {
    int read() => b;
    b += 10;
    return '${read()} $b';
  }
  return 'none';
}

String ofEscapingClosures(Object o) {
  final all = <String Function()>[];
  for (final x in [o, o]) {
    switch (x) {
      case [int b] || (int b,) when (() => b)() > 0:
        all.add(() => '${b++}');
    }
  }
  return [for (final f in all) '${f()}${f()}'].join(' ');
}

String ofThree(Object o) {
  if (o case [String b] || (String b,) || {'b': String b}) {
    final add = () => b += '!';
    add();
    add();
    return b;
  }
  return 'none';
}

String ofNested(Object o) {
  if (o case ([int a] || (int a,), [double b] || (double b,) && (_,))) {
    void both() {
      a++;
      b /= 2;
    }

    both();
    both();
    return '$a $b';
  }
  return 'none';
}

Future<String> suspended(Object o) async {
  switch (o) {
    case [num b] || (num b,):
      final add = (num x) => b += x;
      await Future<void>.value();
      add(1);
      await Future<void>.value();
      add(0.5);
      return '$b';
  }
  return 'none';
}

Iterable<int> yielded(Object o) sync* {
  if (o case [int b] || (int b,)) {
    final next = () => b++;
    yield next();
    yield next();
    yield b;
  }
}

List<int Function()> counters(List<Object> all) => [
      for (final o in all)
        if (o case [int b] || (int b,)) () => b++,
    ];

Future<void> main() async {
  for (final o in <Object>[
    [1],
    (2,),
    3,
  ]) {
    print('${writtenByClosure(o)} ${writtenByBody(o)}');
    print('${ofEscapingClosures(o)} ${await suspended(o)} ${yielded(o)}');
  }
  for (final o in <Object>[
    ['a'],
    ('b',),
    {'b': 'c'},
    3,
  ]) {
    print(ofThree(o));
  }
  print(ofNested(([1], [8.0])));
  print(ofNested(((2,), (4.0,))));
  final c = counters([
    [5],
    (7,),
    'x',
  ]);
  print([for (var i = 0; i < 2; i++) ...c.map((f) => f())]);
}
