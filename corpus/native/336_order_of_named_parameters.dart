// The type of a tear-off keeps the named parameters in the order of the
// declaration, also after an instantiation, and is not `==` to that of another
// order; every other function type has them in alphabetical order.
void f({int? or, int n = 0}) {}
void h({int n = 0, int? or}) {}
typedef T = void Function({int? or, int n});

class A {
  A({int z = 0, int b = 0});
  A.n({int z = 0, int b = 0});
  factory A.fac({int z = 0, int b = 0}) => A();
  factory A.red({int z, int b}) = A;
  static void s({int z = 0, int b = 0}) {}
  void m<X extends num>(X x, {required String z, List<X>? a}) {}
  void call({int z = 0, int b = 0}) {}
  void Function({int z, int b}) get g => call;
  void over({int z = 0, int b = 0}) {}
  void rec(({int z, int b}) r, void Function({int z, int b}) k, {int z = 0, int b = 0}) {}
}

class B extends A {
  @override
  void over({int b = 0, int z = 0, int a = 0}) {}
}

class B2 extends A {
  @override
  void over({int b = 0, int z = 0}) {}
}

extension E on int {
  void e({int z = 0, int b = 0}) {}
  static void es({int z = 0, int b = 0}) {}
}

extension type X(int i) {
  X.c({int z = 0, int b = 0}) : i = 0;
  void xm({int z = 0, int b = 0}) {}
}

mixin M {}
class SM = A with M;

class SS extends A {
  SS({super.z, super.b, int a = 0});
}

class G<T> {
  G({T? z, int b = 0});
  void m<X>({X? z, T? b}) {}
}

abstract class CB<T> {
  void m({covariant T? z, int b = 0});
}

class CI extends CB<int> {
  @override
  void m({covariant int? z, int b = 0}) {}
}

R gen<R>({R? z, int b = 0}) => throw 1;

void out(String n, Object? o) => print('$n ${o.runtimeType}');

void main() {
  final a = A();
  out('f', f);
  out('h', h);
  print([
    f.runtimeType == h.runtimeType,
    f.runtimeType == T,
    h.runtimeType == T,
    f.runtimeType == f.runtimeType,
    {f.runtimeType, h.runtimeType, T}.length,
    f is T,
    [f].runtimeType == [h].runtimeType,
  ]);
  for (final x in [A.new, A.n, A.fac, A.red, A.s, SM.new, SS.new]) {
    out('static', x);
  }
  for (final x in [a.m, a.m<int>, a.call, a.g, a.rec]) {
    out('member', x);
  }
  for (final x in [a, B(), B2()]) {
    out('override', x.over);
  }
  out('e', 1.e);
  out('es', E.es);
  out('xm', X(1).xm);
  out('X.c', X.c);
  void local({int z = 0, int b = 0}) {}
  out('local', local);
  out('literal', ({int z = 0, int b = 0}) {});
  out('list', [f]);
  out('G.new', G.new);
  out('G<int>.new', G<int>.new);
  G<int> Function({int z, int b}) context = G.new;
  out('context', context);
  out('G.m', G<int>().m);
  out('G.m<String>', G<int>().m<String>);
  out('covariant', CI().m);
  out('covariant', (CI() as CB).m);
  out('gen', gen);
  int Function({int z, int b}) instance = gen;
  out('instance', instance);
  const constants = [gen<int>, G<int>.new, f];
  for (final x in constants) {
    out('const', x);
  }
  out('dart:core', DateTime.now().copyWith);
  dynamic d = f;
  try {
    print(d as int);
  } catch (e) {
    print(e);
  }
  print(d);
}
