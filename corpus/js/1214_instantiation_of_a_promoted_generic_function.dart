// A generic function that only the flow knows to be one is instantiated by its context,
// and one that is not generic any more is called without type arguments.
T id<T>(T x) => x;
A first<A, B>(A a, B b) => a;
T last<T>(T a, T b) => b;
int twice(int Function(int) f) => f(f(20));
typedef Same = T Function<T>(T);

void loop(Object o) {
  while (o is Same) {
    int Function(int) g = o;
    print('${g(1)} ${(g as Object) is int Function(int)} ${identical(g, o)}');
    break;
  }
}

void tested(Object o) {
  if (o is Same) {
    int Function(int) g = o;
    print(g(2));
  }
}

void negated(Object? o) {
  if (o is! Same) return;
  int Function(int) g = o;
  print(g(3));
}

void casted(Object? o) {
  o as Same;
  final int Function(int) g = o;
  print(g(4));
}

void nullable(Same? f) {
  while (f != null) {
    int Function(int) g = f;
    print(g(5));
    break;
  }
  int Function(int)? h = f;
  print(h?.call(6));
}

void argument(Object o) {
  for (; o is Same;) {
    print(twice(o));
    print([1, 2].map<int>(o).toList());
    print(<int Function(int)>[o, (o)].map((f) => f(7)).toList());
    break;
  }
}

int Function(int) returned(Object o) {
  while (o is Same) {
    return o;
  }
  throw 'none';
}

Future<int Function(int)> waited(Object o) async {
  while (o is Same) {
    await null;
    return o;
  }
  throw 'none';
}

void switched(Object o) {
  switch (o) {
    case Same f:
      int Function(int) g = f;
      print(g(8));
  }
}

// The function that the variable has now, not the one it had.
void replaced() {
  Object? o;
  o = id;
  o = first;
  while (o is A Function<A, B>(A, B)) {
    int Function(int, String) g = o;
    print(g(9, 'a'));
    break;
  }
  o = last;
  while (o is T Function<T>(T, T)) {
    int Function(int, int) g = o;
    print(g(9, 10));
    break;
  }
  o = (int x) => x + 1;
  while (o is int Function(int)) {
    print(twice(o));
    break;
  }
}

class Held {
  Held(this._o, this._f);
  final Object _o;
  final Same? _f;
  void run() {
    while (_o is Same) {
      int Function(int) g = _o;
      print(g(11));
      print(twice(this._o));
      break;
    }
    if (_f == null) return;
    int Function(int) h = _f;
    print(h(12));
  }
}

void ofObject(Held h) {
  while (h._o is Same) {
    int Function(int) g = h._o;
    print(g(13));
    break;
  }
}

// A local function that reads itself.
void local() {
  T inner<T>(T x, int n) {
    if (n == 0) return x;
    int Function(int, int) g = inner;
    final all = [inner];
    String Function(String, int) h = all.first;
    Object o = all.first;
    while (o is U Function<U>(U, int)) {
      bool Function(bool, int) b = o;
      print('${g(14, 0)} ${h('a', 0)} ${b(true, 0)}');
      break;
    }
    return inner(x, n - 1);
  }

  print(inner(1.5, 1));
}

// The `?` that a null-aware chain adds comes after the instantiation.
class Chained {
  Chained([this.held]);
  final Object? held;
  T gen<T>(T x) => x;
  Same make() => gen;
  Same? maybe(bool b) => b ? gen : null;
  Same operator [](int i) => gen;
}

void chain(Chained? c, List<Same>? all) {
  int Function(int)? g = c?.gen;
  print(g?.call(1));
  g = c?.make();
  print(g?.call(2));
  g = c?[0];
  print(g?.call(3));
  g = all?[0];
  print(g?.call(4));
  g = all?.first;
  print(g?.call(5));
  g = (c?.make());
  print(g?.call(6));
  g = c?.maybe(c.held != null);
  print(g?.call(7));
  print(
      <int Function(int)?>[c?.gen, all?.last].map((f) => f?.call(8)).toList());
}

int Function(int)? chained(Chained? c) => c?.gen;

Future<int Function(int)?> waitedChain(Chained? c) async => c?.make();

Future<int Function(int)?> waitedIndex(List<Same>? all) async {
  await null;
  return all?[0];
}

Future<int Function(int)?> waitedParentheses(Chained? c) async => (c?.gen);

// The type of a generic function that reads itself, inside another type.
bool check(Object value) => value is List<Same>;
bool record(Object value) => value is (Same, int);

T top<T>(T x) {
  print('${check([top])} ${record((top, 1))}');
  return x;
}

class Method {
  T m<T>(T x) {
    print('${check([m])} ${record((m, 1))}');
    return x;
  }
}

void ofItself() {
  T nested<T>(T x) {
    print(
        '${check([nested])} ${record((nested, 1))} ${check([nested, nested])}');
    print(<String, Object>{'a': nested}['a'] is Same);
    print(check({1: nested}.values.toList()));
    print('${[(x, nested)] is List<(String, Same)>} ${{
      x: nested
    } is Map<int, Same>}');
    return x;
  }

  nested<String>('x');
  top<String>('x');
  Method().m<String>('x');
}

// Inside a generic function that its own context instantiates.
void itsOwn(Object o) {
  final void Function(int) run = <T>(T x) {
    while (o is Same) {
      T Function(T) g = o;
      print('${g(x)} $T ${g is int Function(int)}');
      break;
    }
  };
  run(15);
}

// The call of a local function: the type is that of the value at the call.
void show(int Function(int) f) => print(f(26));
void generic(R Function<R>(R) f) => print('${f(27)} ${f<num>(28)}');

void called(void Function(int Function(int))? take, int Function<A>(A, int)? pick) {
  while (take != null) {
    take(id);
    break;
  }
  for (; pick != null;) {
    print(pick('a', 29));
    pick = null;
  }
  Object? o;
  o = id;
  o = (int x) => x + 1;
  while (o is int Function(int)) {
    print(o(29));
    o = null;
  }
  Object p = show;
  while (p is void Function(int Function(int))) {
    p(id);
    p = generic;
  }
  while (p is void Function(R Function<R>(R))) {
    p(id);
    p = 1;
  }
  T inner<T>(T x, int n) {
    if (n == 0) return x;
    print(inner(n, 0) + 1);
    print('${inner<List<T>>([x], 0) is List<String>} ${T == String}');
    return inner(x, n - 1);
  }

  print(inner('b', 1));
}

void main() async {
  called(show, <A>(a, n) => n);
  called(null, null);
  loop(id);
  tested(id);
  negated(id);
  casted(id);
  nullable(id);
  argument(id);
  print(returned(id)(7));
  print((await waited(id))(7));
  switched(id);
  replaced();
  Held(id, id).run();
  ofObject(Held(id, null));
  local();
  ofItself();
  itsOwn(id);
  chain(Chained(), [id]);
  chain(Chained(1), [id]);
  chain(null, null);
  for (final c in [Chained(), null]) {
    print(chained(c)?.call(9));
    print((await waitedChain(c))?.call(10));
    print((await waitedIndex(c == null ? null : [id]))?.call(11));
    print((await waitedParentheses(c))?.call(12));
  }
}
