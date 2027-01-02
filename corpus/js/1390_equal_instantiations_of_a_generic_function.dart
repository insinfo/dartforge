// ddc-wrong: dartdevc 3.6.2 and 3.14.5 give two equal instantiations of a generic function different hash codes (UP249); the VM and dart2js are right.
// JS343: two instantiations of the same generic function with the same type
// arguments are equal, and have the same hashCode: a set keeps one of them
// and a map finds the other. A static function, a method of an object, a
// local function; other type arguments, or another object, make another
// function.
T id<T>(T x) => x;

class C {
  T m<T>(T x) => x;
  static T s<T>(T x) => x;
}

void same(String what, Object a, Object b) {
  print('$what: ${a == b} ${a.hashCode == b.hashCode} ${{a, b}.length} '
      '${{a: 1}[b]}');
}

void main() {
  final T Function<T>(T) g = id;
  final int Function(int) a = g, b = g;
  same('top-level', a, b);
  final int Function(int) direct = id;
  same('top-level, directly', a, direct);
  final String Function(String) text = id;
  print('other type: ${a == text} ${{a, text}.length}');

  final c = C();
  final int Function(int) m1 = c.m, m2 = c.m;
  same('method', m1, m2);
  final int Function(int) other = C().m;
  print('other object: ${m1 == other} ${{m1, other}.length}');

  final int Function(int) s1 = C.s, s2 = C.s;
  same('static method', s1, s2);

  T local<T>(T x) => x;
  final int Function(int) l1 = local, l2 = local;
  same('local function', l1, l2);

  final fs = <int Function(int)>{};
  for (var i = 0; i < 3; i++) {
    fs.add(id);
    fs.add(c.m);
  }
  print(fs.length);
}
