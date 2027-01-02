// Extension types over classes of the program and of the SDK: the objects are of the
// representation, and never of a class that the extension type would be.
class A {
  int n = 1;
  int get x => n;
  void m([int v = 3]) => print('A.m $v');
  void named({int k = 4}) => print('A.named $k');
}

class B extends A {
  int get x => 2;
  void m([int v = 5]) => print('B.m $v');
  void named({int k = 6}) => print('B.named $k');
}

extension type V(A a) implements A {
  int get x => 100;
  void m([int v = 7]) => print('V.m $v');
}

extension type Plain(B b) implements B {}

class Caller {
  void m([int v = 3]) => print('Caller.m $v');
  int call(int x) => x;
}

class SubCaller extends Caller {
  void m([int v = 5]) => print('SubCaller.m $v');
}

extension type Redeclared(Caller a) implements Caller {
  void m([int v = 7]) => print('Redeclared.m $v');
  int call(int x) => x + 100;
  void inside() {
    final f = m;
    f();
    final g = this.m;
    g(1);
  }
}

extension type Inheriting(Caller a) implements Caller {
  void inside() {
    final f = m;
    f();
    final g = this.m;
    g(1);
  }
}

void tearoffs(Caller a) {
  final v = Redeclared(a);
  v.inside();
  final f = v.m;
  f();
  if (v case Redeclared(:final m)) m();
  final int Function(int) c = v.call;
  print([c(1), v(1)]);
  final w = Inheriting(a);
  w.inside();
  w.m();
  final h = w.m;
  h();
  if (w case Inheriting(:final m)) m();
  print([w(1), w.call(2)]);
}

class Secret {
  int _n = 1;
  int get n => _n;
}

extension type Open(Secret s) implements Secret {
  int get _n => 100;
  int get both => _n + s._n;
}

extension type Id(int i) implements int {
  int operator +(int o) => i - o;
}

extension type Name(String s) implements String {
  int get length => -1;
}

extension type L<T>(List<T> l) implements List<T> {
  T operator [](int i) => l[l.length - 1 - i];
}

int plus(int a, int b) => a + b;

void main() {
  for (final A a in [A(), B()]) {
    print(a.x);
    a.m();
    a.named();
    final f = a.m;
    f();
    print(f.runtimeType);
    final V v = V(a);
    print(v.x);
    v.m();
    v.named();
    print(v is B);
    print((v as A).x);
  }
  Plain(B()).m();
  tearoffs(Caller());
  tearoffs(SubCaller());
  final open = Open(Secret());
  print([open.n, open._n, open.both]);
  final Id id = Id(5);
  print(id + 2);
  print(plus(id, 2));
  num n = id;
  print(n + 2);
  print(n.compareTo(3));
  Object o = id;
  print(o is int);
  print(switch (o) { int i => i + 1, _ => 'other' });
  final Name s = Name('abc');
  print(s.length);
  print((s as String).length);
  print(s + 'd');
  print(s == 'abc');
  print(s.codeUnitAt(0));
  final l = L([1, 2, 3]);
  print(l[0]);
  print((l as List<int>)[0]);
  for (final x in l) {
    print(x);
  }
  print(l.map((x) => x + 1).toList());
  print(id.toString());
}
