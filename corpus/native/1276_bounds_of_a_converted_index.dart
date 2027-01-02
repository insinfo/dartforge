// A callable object that becomes a function in the index of a compound assignment:
// the instantiation of a generic `call` checks the bounds that the object has, and
// throws before the read, before the value or before the write, as the cast of a
// `dynamic` index does. dart2js does not check these bounds.
class Key<T> {
  void call<S extends T>(S x) {}
}

class Cells {
  int operator [](Object k) {
    print('read');
    return 1;
  }

  void operator []=(void Function(String) k, int v) {
    print('write');
  }
}

class Maybe {
  int? operator [](Object k) {
    print('read');
    return null;
  }

  void operator []=(void Function(String) k, int? v) {
    print('write');
  }
}

int rhs() {
  print('rhs');
  return 1;
}

void run(String name, void Function() f) {
  print('- $name');
  try {
    f();
  } on TypeError {
    print('type');
  }
}

class Reads {
  int operator [](void Function(String) k) {
    print('read');
    return 1;
  }

  void operator []=(Object k, int v) => print('write');
}

void main() {
  final Key<Object> k = Key<int>();
  final c = Cells();
  run('statement', () {
    c[k] += rhs();
  });
  run('used', () => print(c[k] += rhs()));
  run('postfix statement', () {
    c[k]++;
  });
  run('postfix used', () => print(c[k]++));
  run('prefix statement', () {
    ++c[k];
  });
  run('prefix used', () => print(++c[k]));
  run('if null', () {
    Maybe()[k] ??= rhs();
  });
  run('if null used', () => print(Maybe()[k] ??= rhs()));
  run('plain', () {
    c[k] = rhs();
  });
  run('alone', () {
    void Function(String) f = k;
    print('made');
    f('x');
  });
  final r = Reads();
  run('read, statement', () {
    r[k] += rhs();
  });
  run('read, used', () => print(r[k]++));
  // With the right bounds nothing throws.
  final Key<Object> right = Key<Object>();
  run('right', () {
    c[right] += rhs();
    print(c[right]++);
    Maybe()[right] ??= rhs();
    r[right]++;
  });
}
