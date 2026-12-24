// A borda do `try` e a ordem de uma criação pelo grafo: o que o corpo escreveu antes de parar, a exceção de uma função pequena que é escrita no lugar, `return`/`break`/`continue` saindo de `try` e `finally` aninhados, e cada etapa da criação de um objeto, inclusive quando ela lança.
final List<String> log = [];
int step(String n, int x) {
  log.add('$n$x');
  if (x > 90) throw 'step$n';
  return x;
}

String taken() {
  final s = log.join(' ');
  log.clear();
  return s;
}

class Box {
  Box(this.v);
  int v;
  Box? next;
}

// Pequenas: são escritas no lugar da chamada.
int read(Box b, int k) {
  if (b.v > k) throw 'read';
  return b.v;
}

int write(Box b, int k) {
  b.v = k;
  if (k > 2) throw b;
  b.v = k + 1;
  return k;
}

int must(Box? b) => b!.v;

/// The body stops in the function written in place: the write before it is
/// seen, the one after it is not, and no read goes to the other side.
String border(Box b, int k) {
  var u = 1;
  b.v = 1;
  final before = b.v;
  try {
    u = 2;
    b.v = 2;
    u = read(b, k) + 10;
    b.v = 3;
    u = write(b, k) + 20;
    b.v = 9;
  } on String catch (e, s) {
    u = u * 100 + b.v;
    b.v += 40;
    if (k == 1) return '$e $u ${b.v} $before ${s is StackTrace}';
  } on Box catch (e) {
    u = u * 1000 + e.v + b.v;
  } finally {
    u += b.v;
    log.add('f$u');
  }
  return '$u ${b.v} $before ${taken()}';
}

/// Unused, but it may throw: it stays inside.
String unused(Box? b) {
  try {
    must(b);
    b!.next!.v;
    return 'read';
  } on TypeError {
    return 'null';
  }
}

int loops(int stop) {
  var u = 0;
  outer:
  for (var i = 0; i < 4; i++) {
    try {
      u += 1;
      try {
        if (i == stop) continue outer;
        u += 10;
        if (i == stop + 1) break;
        if (i == stop + 2) throw 'x';
        u += step('l', i);
      } finally {
        u += 100;
        if (i == 2) continue;
      }
      u += 1000;
    } catch (e) {
      u += 10000;
      if (stop == 0) break outer;
    } finally {
      u += 100000;
      if (i == 3) return -u;
    }
    log.add('$u');
  }
  return u;
}

/// The value of the `return` is computed before the `finally`.
int returned(Box b) {
  var u = 5;
  try {
    return u + b.v;
  } finally {
    u = 7;
    b.v = 8;
  }
}

int replaced(Box b) {
  while (true) {
    try {
      try {
        return b.v;
      } finally {
        b.v++;
        if (b.v < 4) continue;
      }
    } finally {
      log.add('r${b.v}');
      if (b.v > 5) return -1;
    }
  }
}

String again(int k) {
  var u = 0;
  try {
    try {
      u = 1;
      if (k == 0) throw 'a';
      if (k == 1) throw Box(3);
      if (k == 2) throw StateError('s');
      u = 2;
    } on String {
      u += 10;
      rethrow;
    } on Box catch (e, s) {
      u += e.v;
      if (s is! StackTrace) return '?';
    } on Error catch (e) {
      u += 20;
      try {
        throw e;
      } on StateError {
        u += 30;
        rethrow;
      } finally {
        u += 40;
      }
    }
    u += 100;
  } catch (e) {
    u += e is String ? 200 : 300;
  }
  return '$u';
}

class Base {
  Base(int x) : b = step('b', x) {
    log.add('Base$b$c');
    step('B', x * 2);
  }
  int c = step('c', 1);
  final int b;
  int get sum => b + c;
}

class Derived extends Base {
  Derived(int x, {int y = 3})
      : d = step('d', y),
        super(step('s', x)) {
    e += step('e', d);
  }
  Derived.of(int x) : this(step('t', x), y: x + 1);
  int e = step('i', 2);
  final int d;
  int? g;
  @override
  int get sum => super.sum * 100 + d * 10 + e + (g ?? 0);
}

class Point {
  Point(this.x, [this.y = 7]);
  final int x;
  int y;
  int z = 4;
}

class Named extends Point {
  Named(super.x, {required int k}) : w = k + 1;
  int w;
}

String make(int a, int b) {
  try {
    final d = Derived(step('p', a), y: step('q', b));
    return '${d.sum} ${taken()}';
  } catch (e) {
    return '$e ${taken()}';
  }
}

String made(int a) {
  try {
    return '${Derived.of(a).sum} ${taken()}';
  } catch (e) {
    return '$e ${taken()}';
  }
}

/// The arguments see the fields as they are before the creation.
int plain(Point p, int a) {
  p.y = a;
  final q = Point(p.y, p.y = a + 1);
  final n = Named(q.y, k: q.x + p.y);
  p.y = 0;
  q.z += n.w;
  return q.x * 1000 + q.y * 100 + q.z * 10 + n.x + n.y;
}

void main() {
  for (var k = 0; k < 5; k++) {
    print(border(Box(0), k));
    taken();
  }
  print([unused(null), unused(Box(1)), unused(Box(1)..next = Box(2))]);
  for (var i = -2; i < 5; i++) {
    print('${loops(i)} ${taken()}');
  }
  final b = Box(1);
  print([returned(b), b.v]);
  print([replaced(Box(1)), replaced(Box(5)), taken()]);
  print([again(0), again(1), again(2), again(3)]);
  for (final a in [1, 45, 46, 91]) {
    print(make(a, 2));
    print(made(a));
  }
  print(make(1, 91));
  print(make(1, 90));
  print([plain(Point(1), 1), plain(Point(1, 2), 3)]);
}
