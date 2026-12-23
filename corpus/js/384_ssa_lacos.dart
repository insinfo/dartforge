// Laços e `finally` pelo grafo: variáveis que trocam de valor juntas, rótulos, leituras que o laço muda, saídas através de `finally`.
final List<String> log = [];

class Cell {
  Cell(this.value, this.limit);
  int value;
  final int limit;
  Cell? next;
  int step() {
    value = value + 1;
    return value;
  }
}

int sum(int n) {
  int s = 0;
  for (int i = 0; i < n; i++) {
    s += i;
  }
  return s;
}

int fib(int n) {
  int a = 0, b = 1;
  while (n > 0) {
    final t = a + b;
    a = b;
    b = t;
    n--;
  }
  return a;
}

String rotate(int n) {
  int a = 1, b = 2, c = 3;
  do {
    final t = a;
    a = b;
    b = c;
    c = t;
    n = n - 1;
  } while (n > 0);
  return '$a$b$c';
}

int swapped(int n) {
  int a = 1, b = 2;
  for (var i = 0; i < n; i = i + 1) {
    final t = a;
    a = b;
    b = t;
  }
  return a * 10 + b;
}

// The body changes what the condition and the next iteration read.
int untilLimit(Cell c) {
  int turns = 0;
  while (c.value < c.limit) {
    c.step();
    turns = turns + c.value;
  }
  return turns * 100 + c.value;
}

int rereads(Cell c, int n) {
  int s = c.value;
  for (int i = 0; i < n; i++) {
    s = s + c.value;
    c.value = c.value + 1;
    s = s * 2 + c.value;
  }
  return s;
}

int length(Cell? c) {
  int n = 0;
  while (c != null) {
    n++;
    c = c.next;
  }
  return n;
}

int breaks(int n) {
  int found = -1;
  for (int i = 0; i < 100; i++) {
    if (i % 2 == 0) continue;
    if (i * i > n) {
      found = i;
      break;
    }
  }
  return found;
}

int labels(int n) {
  int count = 0;
  outer:
  for (int i = 0; i < n; i++) {
    for (int j = 0; j < n; j++) {
      if (j == i) continue outer;
      if (i + j > 5) break outer;
      count = count + 1;
    }
    count = count + 100;
  }
  return count;
}

int block(int x) {
  int r = 0;
  done:
  {
    if (x > 2) {
      r = 1;
      break done;
    }
    r = 2;
    if (x > 1) break done;
    r = r + 3;
  }
  return r * 10 + x;
}

int returnsInside(int n) {
  for (int i = 0;; i++) {
    if (i * i >= n) return i;
  }
}

int neverRuns(Cell? c) {
  int s = 0;
  for (int i = 0; i < 0; i++) {
    s = s + c!.limit;
  }
  return s;
}

int afterContinue(int n) {
  int s = 0;
  int i = 0;
  while (i < n) {
    i = i + 1;
    if (i == 2) {
      s = s + 100;
      continue;
    } else if (i == 4) {
      continue;
    }
    s = s + i;
  }
  return s;
}

int same(int a, int b) => a == b ? 1 : 0;
int inlinedInLoop(int n) {
  int s = 0;
  for (int i = 0; i < n; i++) {
    s = s * 2 + same(i, 1) + same(i, 3);
  }
  return s;
}

void mark(String s) => log.add(s);

int guarded(Cell c, bool fail) {
  final before = c.value;
  c.value = 1;
  try {
    c.value = 2;
    if (fail) throw StateError('x');
    mark('body');
  } finally {
    mark('f${c.value}');
    c.value = before + 10;
  }
  return c.value;
}

int returnsThrough(Cell c) {
  try {
    c.value = 5;
    return c.value;
  } finally {
    c.value = 6;
  }
}

int breaksThrough(Cell c) {
  int turns = 0;
  while (true) {
    c.value = 1;
    try {
      c.value = 2;
      if (c.limit > 0) break;
    } finally {
      c.value = 3;
    }
  }
  return c.value * 10 + turns;
}

int overridden(Cell c) {
  for (;;) {
    try {
      return c.step();
    } finally {
      if (c.value > 3) break;
      continue;
    }
  }
  return -c.value;
}

int labelled(Cell c) {
  out:
  {
    c.value = 7;
    try {
      c.step();
      if (c.value == 8) break out;
      mark('no');
    } finally {
      c.value = 9;
    }
    mark('no');
  }
  return c.value;
}

String caught(int Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return 'error';
  }
}

void main() {
  print([for (int i = 0; i < 12; i++) sum(i)]);
  print([for (int i = 0; i < 12; i++) fib(i)]);
  print([for (int i = 0; i < 5; i++) rotate(i)]);
  print([for (int i = 0; i < 4; i++) swapped(i)]);
  print([untilLimit(Cell(2, 6)), untilLimit(Cell(9, 6)), rereads(Cell(2, 0), 4)]);
  print([length(null), length(Cell(1, 1)..next = (Cell(2, 2)..next = Cell(3, 3)))]);
  print([breaks(0), breaks(10), breaks(80), breaks(1000000)]);
  print([for (int i = 0; i < 6; i++) labels(i)]);
  print([for (int i = 0; i < 5; i++) block(i)]);
  print([returnsInside(0), returnsInside(17), neverRuns(null), afterContinue(6)]);
  print([for (int i = 0; i < 6; i++) inlinedInLoop(i)]);
  final c = Cell(3, 1);
  print([guarded(c, false), c.value]);
  print([caught(() => guarded(c, true)), c.value]);
  print([returnsThrough(c), c.value, breaksThrough(c), c.value]);
  print([overridden(Cell(0, 0)), overridden(Cell(9, 0)), labelled(c)]);
  print(log);
}
