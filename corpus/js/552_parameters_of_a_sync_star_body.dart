// ddc-wrong: dartdevc 3.6.2 and 3.14.5 keep one copy of the named parameters for all the iterators (UP52), so the second one of `c` starts at 0; the VM and dart2js are right.
// Each iterator of a `sync*` function starts from the arguments, whatever another one assigned to the parameters.
Iterable<int> a(int n) sync* {
  yield n++;
  yield n++;
}

Iterable<int> b([int n = 3]) sync* {
  n += 1;
  yield n;
}

Iterable<int> c({int n = 3}) sync* {
  while (n > 0) yield n--;
}

Iterable<int> d(int n) sync* {
  void inc() {
    n++;
  }

  inc();
  yield n;
  inc();
  yield n;
}

Iterable<int> e(int n) sync* {
  var k = n;
  yield k++;
  yield k;
}

Iterable<T> f<T>(T x, T y) sync* {
  yield x;
  x = y;
  yield x;
}

Iterable<int> g(int n) sync* {
  if (n > 0) {
    yield n;
    n--;
    yield* g(n);
    yield n;
  }
}

Iterable<int> h(int? n) sync* {
  n ??= 5;
  yield n;
  n = null;
}

Iterable<int> p((int, int) r) sync* {
  var (x, y) = r;
  r = (y, x);
  yield x;
  yield r.$1;
}

Iterable<int Function()> cl(int n) sync* {
  yield () => n;
  n++;
  yield () => n;
}

class K {
  int f;
  K(this.f);
  Iterable<int> m(int n) sync* {
    yield n + f;
    n++;
    f++;
    yield n;
  }

  Iterable<int> operator +(int n) sync* {
    yield n++;
    yield n;
  }

  static Iterable<int> s(int n) sync* {
    yield n++;
    yield n;
  }
}

extension X on int {
  Iterable<int> up(int n) sync* {
    yield this + n++;
    yield n;
  }
}

void main() {
  void two<T>(String s, Iterable<T> it) {
    print('$s ${it.toList()} ${it.toList()} ${it.length} ${it.first}');
    final i = it.iterator, j = it.iterator;
    final z =
        '${i.moveNext() ? i.current : '-'} ${i.moveNext() ? i.current : '-'} ${j.moveNext() ? j.current : '-'}';
    print(z);
  }

  two('a', a(3));
  two('b', b());
  two('b2', b(7));
  two('c', c());
  two('d', d(1));
  two('e', e(1));
  two('f', f(1, 2));
  two('g', g(3));
  two('h', h(null));
  two('p', p((1, 2)));
  final q = cl(1);
  print([for (final x in q) x()]);
  print(q.toList().map((x) => x()).toList());
  print(q.toList().map((x) => x()).toList());
  final k = K(1);
  final m = k.m(1);
  print(m.toList());
  print(m.toList());
  two('op', k + 4);
  two('st', K.s(4));
  two('ext', 5.up(1));
  Iterable<int> loc(int n) sync* {
    yield n++;
    yield n;
  }

  two('loc', loc(1));
  final an = (int n) sync* {
    yield n++;
    yield n;
  };
  two('an', an(1));
  var o = 1;
  Iterable<int> cap() sync* {
    yield o++;
  }

  final cc = cap();
  print('${cc.toList()} ${cc.toList()}');
  for (var i = 0; i < 2; i++) {
    final it = a(i);
    print('${it.toList()} ${it.toList()}');
  }
}
