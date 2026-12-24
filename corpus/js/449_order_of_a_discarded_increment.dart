// Discarded increments of an element whose index is `dynamic`: only a suffix
// one and a compound assignment convert the index for `[]=` before the read;
// the prefix ones count as used values (JS41).
class N {
  int operator [](num i) {
    print('read $i');
    return 1;
  }

  void operator []=(int i, int v) => print('write $i $v');
}

class S extends N {
  void prefix(dynamic d) {
    ++super[d];
  }

  void suffix(dynamic d) {
    super[d]--;
  }

  void compound(dynamic d) {
    super[d] += 2;
  }

  void own(dynamic d) {
    --this[d];
  }
}

class Plain {}

extension Ex on Plain {
  int operator [](num i) {
    print('Ex read $i');
    return 1;
  }

  void operator []=(int i, int v) => print('Ex write $i $v');

  void inside(dynamic d) {
    ++this[d];
  }

  void insideSuffix(dynamic d) {
    this[d]++;
  }
}

extension type Id(int i) {
  int operator [](num i) {
    print('Id read $i');
    return 1;
  }

  void operator []=(int i, int v) => print('Id write $i $v');
}

void run(String name, void Function() f) {
  print('-- $name');
  try {
    f();
  } on TypeError {
    print('TypeError');
  }
}

Future<void> later(N n, dynamic d) async {
  try {
    ++n[await Future<dynamic>.value(d)];
  } on TypeError {
    print('TypeError');
  }
  try {
    n[await Future<dynamic>.value(d)]++;
  } on TypeError {
    print('TypeError');
  }
}

void test(dynamic d) {
  final n = N();
  final s = S();
  N? some = n;
  if (identical(d, n)) some = null;
  final p = Plain();
  final id = Id(1);
  run('++a[d];', () {
    ++n[d];
  });
  run('--a[d];', () {
    --n[d];
  });
  run('a[d]++;', () {
    n[d]++;
  });
  run('a[d]--;', () {
    n[d]--;
  });
  run('a[d] += 1;', () {
    n[d] += 1;
  });
  run('=> ++a[d]', () => ++n[d]);
  run('=> a[d]++', () => n[d]++);
  run('print(++a[d])', () => print(++n[d]));
  run('print(a[d]++)', () => print(n[d]++));
  run('(++a[d]);', () {
    (++n[d]);
  });
  run('(a[d]++);', () {
    (n[d]++);
  });
  run('(a[d] += 1);', () {
    (n[d] += 1);
  });
  run('for prefix', () {
    for (var i = 0; i < 1; i++, ++n[d]) {}
  });
  run('for suffix', () {
    for (var i = 0; i < 1; i++, n[d]++) {}
  });
  run('for compound', () {
    for (n[d] -= 1; false;) {}
  });
  run('for start prefix', () {
    for (++n[d]; false;) {}
  });
  run('cascade', () {
    n..[d] += 1;
  });
  run('++a?[d];', () {
    ++some?[d];
  });
  run('a?[d]++;', () {
    some?[d]++;
  });
  run('a?[d] += 1;', () {
    some?[d] += 1;
  });
  run('++super[d];', () => s.prefix(d));
  run('super[d]--;', () => s.suffix(d));
  run('super[d] += 2;', () => s.compound(d));
  run('--this[d];', () => s.own(d));
  run('extension prefix', () {
    ++p[d];
  });
  run('extension suffix', () {
    p[d]++;
  });
  run('Ex(p) prefix', () {
    ++Ex(p)[d];
  });
  run('Ex(p) suffix', () {
    Ex(p)[d]++;
  });
  run('extension inside prefix', () => p.inside(d));
  run('extension inside suffix', () => p.insideSuffix(d));
  run('extension type prefix', () {
    ++id[d];
  });
  run('extension type suffix', () {
    id[d]++;
  });
  run('extension type compound', () {
    id[d] += 1;
  });
}

Future<void> main() async {
  test(1.5);
  test(1);
  await later(N(), 2.5);
}
