// A local is called with the type that it has there, not with that of the value that it was
// given in a branch, a loop or a closure. The call of a value of type `Function` is a dynamic
// one: the arguments are counted, and a generic function takes the bounds of its type
// parameters.
T id<T>(T x) => x;
Type bound<S extends num>(S x) => S;
int inc(int x) => x + 1;
int dec(int x) => x - 1;
int two(int x, [int y = 5]) => x + y;
int nam(int x, {int y = 5}) => x + y;
int need(int x, {required int y}) => x * y;

class Adder {
  int call(int x) => x + 10;
}

class Base {
  Object call(int x) => x;
}

class Derived extends Base {
  String call(int x, [int y = 3]) => 'd$x$y';
}

final bool no = DateTime.now().year < 2000;
final bool yes = !no;

void t(String name, Object? Function() f) {
  try {
    print('$name ${f()}');
  } on NoSuchMethodError {
    print('$name no such method');
  }
}

void writes() {
  t('again', () { Function? f; f = id; f = inc; return f(1); });
  t('again generic', () { Function? f; f = inc; f = id; return f('a'); });
  t('if', () { Function? f; if (yes) { f = id; } else { f = inc; } return f(1); });
  t('else', () { Function? f; if (no) { f = id; } else { f = inc; } return f(1); });
  t('else generic', () { Function? f; if (no) { f = inc; } else { f = id; } return f('b'); });
  t('value', () { Function? f = inc; if (no) f = id; return f(1); });
  t('switch', () { Function? f; switch (no) { case true: f = id; default: f = inc; } return f(4); });
  t('try', () { Function? f; try { if (no) f = id; else throw 1; } on int { f = inc; } return f(4); });
  t('loop', () {
    Function? f;
    f = id;
    for (var i = 0; i < 2; i++) {
      if (f != null && i == 1) return f(7);
      f = inc;
    }
    return 0;
  });
  t('closure', () {
    Function? f;
    f = inc;
    Object? read() { final g = f; if (g != null && f != null) return g('c'); return 0; }
    f = id;
    return read();
  });
  t('pattern', () { Function? f; f = inc; (f, _) = (id as Function, 1); return f('d'); });
  t('null again', () { Function? f; f = inc; f = null; f = dec; return f(3); });
  t('same type', () { Function? f; if (yes) { f = inc; } else { f = dec; } return f(3); });
}

int parameter(Function? f) {
  if (no) f = id;
  if (f == null) return 0;
  return f(3);
}

int given(Function? f) {
  f = inc;
  f = id;
  return f(3);
}

void arguments() {
  t('none', () { Function? f; f = inc; return f(); });
  t('more', () { Function? f; f = inc; return f(1, 2); });
  t('optional', () { Function? f; f = two; return [f(1), f(1, 2)]; });
  t('optional more', () { Function? f; f = two; return f(1, 2, 3); });
  t('named', () { Function? f; f = nam; return [f(1), f(1, y: 2)]; });
  t('unknown', () { Function? f; f = nam; return f(1, z: 2); });
  t('required', () { Function? f; f = need; return f(2, y: 3); });
  t('missing', () { Function? f; f = need; return f(2); });
  t('type argument', () { Function? f; f = inc; return f<int>(1); });
  t('type arguments', () { Function? f; f = id; return f<int>(1); });
  t('bound', () { Function? f; f = bound; return [f(1), f<double>(2.5)]; });
  t('literal', () { Function? f; f = (x) => '$x ${x is List<int>}'; return [f([1]), f(<int>[2])]; });
  t('argument', () { Function? f; f = (int Function(int) g) => g(1); return f(inc); });
}

// The value that another branch gives the local is not a function, or not of its class.
void objects() {
  t('function or object', () { Object? o; if (no) { o = Adder(); } else { o = inc; } o as Function; return o(1); });
  t('generic or object', () { Object? o; if (no) { o = Adder(); } else { o = id; } o as Function; return [o('a'), o<int>(1)]; });
  t('generic or function', () { Object? o; if (no) { o = inc; } else { o = id; } if (o is! Function) return 0; return o('a'); });
  t('function type', () { Object? o; if (no) { o = Adder(); } else { o = (int x) => x + 3; } o as int Function(int); return o(1) + 1; });
  t('generic type', () { Object? o; if (no) { o = Adder(); } else { o = id; } o as T Function<T>(T); return [o('a'), o<int>(1)]; });
  t('object or function', () { Object? o; if (no) { o = inc; } else { o = Adder(); } o as Adder; return o(1) + 1; });
  t('object or generic', () { Object? o; if (no) { o = id; } else { o = Adder(); } return o is Adder ? o(1) : 0; });
  t('other class', () { Object? o; if (no) { o = Derived(); } else { o = Adder(); } o as Adder; return o(1) + 1; });
  t('superclass', () { Base? o; if (no) { o = Derived(); } else { o = Base(); } return [o(1), o(2) == 2]; });
  t('subclass', () { Base? o; if (no) { o = Base(); } else { o = Derived(); } return [o(1), o is Derived]; });
}

void main() {
  writes();
  objects();
  print([parameter(inc), parameter(null), given(null)]);
  arguments();
  Function? f;
  f = inc;
  var s = 0;
  for (var i = 0; i < 4; i++) {
    s += f(i) as int;
  }
  print(s);
}
