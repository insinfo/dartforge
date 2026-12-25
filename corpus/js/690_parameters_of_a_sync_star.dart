// ddc-wrong: dartdevc 3.6.2 copies the positional parameters for each iterator, but not the named ones (UP52); the VM and dart2js copy them all.
// JS118. Each iterator of a `sync*` has its own parameters: what one
// iteration writes in them the others do not see.
class P {
  final int base;
  P(this.base);

  Iterable<int> method(int i, [int step = 1]) sync* {
    while (i < base) {
      yield i;
      i += step;
      step++;
    }
  }
}

extension on int {
  Iterable<int> down(int to) sync* {
    for (; to < this; to++) {
      yield to;
    }
  }
}

extension type T(int v) {
  Iterable<int> up(int n) sync* {
    n--;
    yield v + n;
  }
}

Iterable<int> first(int i) sync* {
  i++;
  i++;
  yield i;
}

Iterable<int> named({int i = 0, required int j}) sync* {
  i += j;
  j++;
  yield i;
  yield j;
}

Iterable<int> captured(int i) sync* {
  void up() => i++;
  up();
  yield i;
  yield* [for (var k = 0; k < 2; k++) i += k];
}

Iterable<S> generic<S>(S a, S b) sync* {
  (a, b) = (b, a);
  yield a;
  yield b;
}

/// Written as the variable of a loop.
Iterable<int> loops(int i, List<int> all, int n) sync* {
  yield i;
  for (i in all) {
    yield i;
  }
  yield* [for (i in all) i * 10];
  n--;
  yield n;
  yield i;
}

/// Written only in a nested function, one `sync*` inside another.
Iterable<int> nested(int i, int fixed) sync* {
  Iterable<int> inner(int k) sync* {
    i++;
    k += fixed;
    yield i + k;
  }

  yield* inner(i);
  yield* inner(i);
}

/// Writes nothing: closures see the parameters of the call.
Iterable<int Function()> read(int i, {int j = 2}) sync* {
  final k = i + j;
  yield () => i * j;
  yield () => k;
}

/// A local that hides the parameter.
Iterable<int> hidden(int i) sync* {
  yield i;
  {
    var i = 5;
    i++;
    yield i;
  }
  yield i;
}

void show(Iterable<Object?> it) {
  final a = it.iterator;
  final b = it.iterator;
  a.moveNext();
  b.moveNext();
  print([a.current, b.current, it.toList(), it.toList(), it.first, it.length]);
}

void main() {
  show(first(0));
  show(P(6).method(0));
  show(P(9).method(1, 2));
  show(5.down(2));
  show(T(3).up(4));
  show(named(j: 2));
  show(named(i: 3, j: 4));
  show(captured(5));
  show(generic('a', 'b'));
  show(loops(1, [7, 8], 3));
  show(nested(1, 10));
  print([for (final f in read(3)) f(), for (final f in read(4, j: 5)) f()]);
  show(hidden(1));
  Iterable<int> local(int n) sync* {
    while (n-- > 0) {
      yield n;
    }
  }

  show(local(3));
  show(((int n) sync* {
    n *= 2;
    yield n;
  })(4));
}
