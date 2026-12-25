// N117. The value that a factory constructor returns is tested when it is
// `dynamic`, as the one of any function: with no test, the members of the class
// would read the memory of another object.
void t(String name, Object? Function(dynamic) f, dynamic right) {
  final out = <String>[];
  for (final dynamic x in <dynamic>[
    'text',
    <int>[1],
    1,
    null,
    right
  ]) {
    try {
      out.add('${f(x)}');
    } on TypeError {
      out.add('TypeError');
    }
  }
  print('$name: ${out.join(', ')}');
}

final Map<String, dynamic> cache = <String, dynamic>{};

class C {
  final int n;
  C(this.n);
  factory C.arrow(dynamic x) => x;
  factory C.block(dynamic x) {
    return x;
  }
  factory C.named({dynamic x}) => x;
  factory C.optional([dynamic x]) => x;
  factory C.conditional(dynamic x) => x == 1 ? C(1) : x;
  factory C.branches(dynamic x) {
    if (x is String) return x as dynamic;
    if (x == null) return C(0);
    return x;
  }
  factory C.cached(dynamic x) {
    cache['c'] = x;
    return cache['c'];
  }
  factory C.cascade(dynamic x) => cache['c'] = x;
  factory C.finally_(dynamic x) {
    try {
      return x;
    } finally {
      cache.clear();
    }
  }
  factory C.caught(dynamic x) {
    try {
      return x;
    } on TypeError {
      return C(-1);
    }
  }
  factory C.closure(dynamic x) {
    C f() => x;
    return f();
  }
  factory C.redirecting(dynamic x) = C.arrow;
}

class D extends C {
  final String s;
  D(super.n, this.s);
  factory D.of(dynamic x) => x;
}

class Box<T> {
  final T value;
  Box(this.value);
  factory Box.of(dynamic x) => x;
  factory Box.block(dynamic x) {
    return x;
  }
}

abstract class Shape {
  num get area;
  factory Shape(dynamic x) => x;
}

class Square implements Shape {
  final num side;
  Square(this.side);
  num get area => side * side;
}

extension type E(int i) {
  factory E.of(dynamic x) => x;
  factory E.block(dynamic x) {
    return x;
  }
}

extension type G<T>(List<T> l) {
  factory G.of(dynamic x) => x;
}

void main() {
  t('arrow', (x) => C.arrow(x).n, C(7));
  t('block', (x) => C.block(x).n, C(7));
  t('named', (x) => C.named(x: x).n, C(7));
  t('optional', (x) => C.optional(x).n, C(7));
  t('omitted', (x) => C.optional().n, C(7));
  t('conditional', (x) => C.conditional(x).n, C(7));
  t('branches', (x) => C.branches(x).n, C(7));
  t('cached', (x) => C.cached(x).n, C(7));
  t('assignment', (x) => C.cascade(x).n, C(7));
  t('finally', (x) => C.finally_(x).n, C(7));
  t('caught inside', (x) => C.caught(x).n, C(7));
  t('closure', (x) => C.closure(x).n, C(7));
  t('redirecting', (x) => C.redirecting(x).n, C(7));
  t('called as a value', (x) {
    final C Function(dynamic) f = C.arrow;
    return f(x).n;
  }, C(7));
  t('called as dynamic', (x) {
    final dynamic f = C.block;
    return f(x).n;
  }, C(7));
  t('subclass', (x) => D.of(x).s, D(1, 'right'));
  t('subclass of a superclass', (x) => D.of(x).s, C(7));
  t('class of the subclass', (x) => C.arrow(x).n, D(8, 'right'));
  t('generic', (x) => Box<int>.of(x).value, Box<int>(7));
  t('generic, another argument', (x) => Box<int>.of(x).value, Box<num>(7));
  t('generic, dynamic', (x) => Box<dynamic>.of(x).value, Box<int>(7));
  t('generic, block', (x) => Box<String>.block(x).value, Box<String>('right'));
  t('generic, inferred', (x) {
    final Box<num> b = Box.of(x);
    return b.value;
  }, Box<int>(7));
  t('abstract class', (x) => Shape(x).area, Square(3));
  t('extension type', (x) => E.of(x).i + 1, 7);
  t('extension type, block', (x) => E.block(x).i + 1, 7);
  t('extension type, generic', (x) => G<int>.of(x).l.length, <int>[1, 2]);
  t('extension type, another argument', (x) => G<int>.of(x).l.length, <num>[1]);
}
