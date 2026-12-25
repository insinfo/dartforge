// The text of the TypeError of a conversion that the program does not write: a condition, an
// assignment, an argument, the source of a loop or spread, and `!` in a pattern.

class G<T> {
  T? x;
}

void t(String name, Object? Function() f) {
  try {
    print('$name: ${f()}');
  } catch (e) {
    print('$name: ${e is TypeError} $e');
  }
}

int integer(dynamic x) => x;
double floating(dynamic x) => x;
bool flag(dynamic x) => x;
num number(dynamic x) => x;
int named({required int count}) => count;

void main() {
  dynamic n, i = 1, s = 'a', d = 2.5, l = <int>[1], g = G<int>();
  int? z = DateTime.now().year < 2000 ? 3 : null;
  t('if', () {
    if (n) {}
    return 0;
  });
  t('while', () {
    while (l) {}
    return 0;
  });
  t('do', () {
    do {} while (s);
    return 0;
  });
  t('for', () {
    for (; d;) {}
    return 0;
  });
  t('not', () => !s);
  t('and', () => d && true);
  t('or', () => i || true);
  t('and, on the right', () => true && n);
  t('or, on the right', () => false || g);
  t('conditional', () => g ? 1 : 2);
  t('not evaluated', () => true || g);
  t('element', () => [if (n) 1]);
  t('local', () {
    bool b = n;
    return b;
  });
  t('int', () => integer(s));
  t('int from double', () => integer(d));
  t('double', () => floating(i));
  t('bool', () => flag(l));
  t('num', () => number(s));
  t('allowed', () => [integer(i), floating(d), flag(false), number(d)]);
  t('dynamic argument', () => (integer as dynamic)(s) + 1);
  t('named argument', () {
    dynamic f = named;
    return f(count: s);
  });
  t('covariant', () {
    g.x = 'a';
    return 0;
  });
  t('string + int', () => s + i);
  t('string + null', () => s + n);
  t('int - string', () => i - s);
  t('loop', () {
    for (final x in i) print(x);
    return 0;
  });
  t('loop over null', () {
    for (final x in n) print(x);
    return 0;
  });
  t('loop over a future', () {
    dynamic f = Future.value(1);
    for (final x in f) print(x);
    return 0;
  });
  t('loop variable', () {
    dynamic strings = ['a'];
    for (int x in strings) print(x);
    return 0;
  });
  t('spread', () => [...i]);
  t('spread of null', () => [...n]);
  t('null-aware spread', () => [...?i]);
  t('null-aware spread of null', () => [...?n]);
  t('null-aware spread in a set', () => {0, ...?s});
  t('null-aware spread in a map', () => {0: 0, ...?i});
  t('spread in a set', () => {0, ...s});
  t('spread in a map', () => {0: 0, ...i});
  t('spread element', () {
    dynamic strings = ['a'];
    return <int>[...strings];
  });
  t('cast', () => g as int);
  t('cast of null', () => n as G<int>);
  t('pattern cast', () {
    if (n case var v as bool) return v;
    return 'no';
  });
  t('pattern !', () {
    if (n case var v!) return v;
    return 'no';
  });
  t('pattern !, declaration', () {
    var (v!) = z;
    return v;
  });
  t('pattern !, record', () {
    var (a!, b) = (z, 2);
    return a + b;
  });
  t('pattern !, constant', () {
    switch (z) {
      case 1!:
        return 'one';
      default:
        return 'another';
    }
  });
  t('pattern !, switch', () => switch (z) { var v! => v });
  t('pattern ?', () {
    if (n case var v?) return v;
    return 'null';
  });
  t('!', () => n!);
  t('constructor', () => throw TypeError());
  print(TypeError());
  print(TypeError().runtimeType);
  print(identical(TypeError(), TypeError()));
  try {
    integer(s);
  } catch (e) {
    print(e.runtimeType);
  }
  try {
    throw TypeError();
  } on TypeError catch (e) {
    print('$e ${e.stackTrace != null}');
  }
}
