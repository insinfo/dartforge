// What is known of a variable after a collection `for`, a loop that tests it, a `finally`, a
// condition kept in a variable, and inside closures (FE92). `typeOf` gives the static type.

Type typeOf<T>(T value) => T;
bool yes() => true;
Null nothing() => null;
Null swallow(Object? _) => null;
Never stop() => throw 'stop';

class C {
  final int? _f;
  C(this._f);
  int add(int a, [int b = 0]) => a + b;
}

// The closure may run after the write: inside it the variable is `int?`.
final top = () {
  int? x = 1;
  final read = () => typeOf(x);
  x = null;
  return read();
}();

class K {
  static final a = () {
    int? x = 1;
    final read = () => x;
    x = null;
    return read is int Function();
  }();
  late final b = () {
    int? x = 1;
    final read = () => x;
    x = null;
    return read is int Function();
  }();
  final Object c, d;
  K(int? x)
      : c = x == null ? 0 : (() => typeOf(x))(),
        d = (x = null) == null;
}

void afterLoops() {
  int? a = int.tryParse('z');
  print([for (; a == null;) a = 5]);
  print(a.isEven);

  int? b = int.tryParse('z');
  print({for (; b == null || b < 3;) 'k$b': b = (b ?? 0) + 2});
  print(b.isEven);

  // The type that a loop tested is of interest after it.
  Object c = 1;
  var n = 0;
  while (n < 1) {
    n++;
    if (c is String) print('no');
  }
  c = 'abc';
  print(c.length);

  Object d = 1;
  for (var i = 0; i < 1; i++) {
    if (d is String) print('no');
  }
  d = 'abcd';
  print(d.length);

  // A name of a pattern is not the variable outside with the same name.
  int? x = int.tryParse('7');
  if (x == null) return;
  for (var i = 0; i < 1; i++) {
    switch (i) {
      case var x:
        x++;
        print(x);
    }
    for (var (x,) in [(1,)]) {
      x++;
      print(x);
    }
  }
  print(x.isEven);
}

void inFinally() {
  int? x = 0;
  try {
    try {
      stop();
    } catch (e) {
      x = null;
      rethrow;
    } finally {
      print(typeOf(x));
    }
  } catch (e) {
    print(e);
  }
}

void inClosures() {
  Object x = 1;
  final read = () => x is int ? typeOf(x) : 'other';
  late final int later = (x = 's').hashCode;
  print(read());
  print(later == 's'.hashCode);
  print(read());

  int? y = 1;
  final readLater = () => typeOf(y);
  late final int unused = (y = null) ?? 2;
  print(readLater());
  print(unused);

  switch (Object()) {
    case Object z:
      if (z is! int) z = 3;
      final read = () => typeOf(z);
      z = 's';
      print(read());
  }
}

void conditions(C k) {
  int q;
  final known = (q = 1) == 1 && k._f != null;
  if (known) print(k._f.isEven);
  print(q);

  int? x = int.tryParse('4');
  x?..add2(x.isEven ? 1 : 2);
  k._f?..add2(k._f.isEven ? 1 : 2);
}

extension on int {
  void add2(int a) => print('${this} $a');
}

void nulls() {
  int q;
  nothing() ?? (q = 1);
  print(q);
  final int r;
  nothing()?.foo(r = 1);
  r = 2;
  print(r);
}

void notNull<T>(T? value) {
  if (value is! Null) {
    Object o = value;
    print(o);
  }
}

void main() {
  print(top);
  print(K.a);
  final k = K(1);
  print(k.b);
  print('${k.c} ${k.d}');
  afterLoops();
  inFinally();
  inClosures();
  conditions(C(6));
  nulls();
  notNull<int>(3);
}
