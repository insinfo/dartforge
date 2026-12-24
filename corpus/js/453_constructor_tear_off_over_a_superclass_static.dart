// A constructor tear-off whose name is also that of a static member of a
// superclass is the tear-off: statics are not inherited, so `C.x` and the
// forwarded `E.x` of `class E = C with M` never read `S.x`. (A constructor
// with the name of a static setter of the superclass is JS31.)
class S {
  static int get x => 42;
  static int y = 7;
  static int z() => 3;
}

class C extends S {
  final int n;
  C(this.n);
  C.x(int v) : n = v * 10;
  C.y(int v) : n = v * 100;
  C.z(int v) : n = v * 1000;
}

mixin M {}

class E = C with M;

class D extends E {
  D.x(int v) : super.x(v + 1);
}

class G<T> extends S {
  final T t;
  G.x(this.t);
}

class GE<T> = G<T> with M;

void main() {
  C Function(int) f = C.x;
  print(f(1).n);
  C Function(int) g = E.y;
  print('${g(1).n} ${g(1) is E}');
  final h = E.z;
  print('${h(1).n} ${h(1) is E}');
  final d = D.x;
  print('${d(1).n} ${d(1) is D}');
  final G<String> Function(String) gx = G.x;
  print(gx('a').t);
  final ge = GE<int>.x;
  print('${ge(2).t} ${ge(2) is GE<int>}');
  print([E.x, E.y].map((k) => k(2).n).toList());
  print(identical(C.x, C.x));
  print(S.x + S.y + S.z());
  print(E.x(2).n);
}
