// Chains of three classes, a value given again, and a factory that redirects.
class A {
  final Object? x;
  final Object? n;
  A([this.x = 1, this.n]);
}

class B extends A {
  B([super.x, super.n]);
}

class C extends B {
  C([super.x, super.n]);
}

class D extends A {
  D([String? super.x]);
}

class N {
  final int a;
  final int? b;
  N({this.a = 7, this.b});
}

class M extends N {
  M({super.a, super.b});
}

class O extends M {
  O({super.a, super.b = 3});
}

class R {
  final int v;
  R._([this.v = 5]);
  factory R([int v]) = S;
}

class S extends R {
  S([super.v = 6]) : super._();
}

class T extends R {
  T([super.v]) : super._();
}

void chains() {
  print([B().x, B().n, C().x, C().n, D().x, D('s').x]);
  print([M().a, M().b, O().a, O().b, O(a: 1).a]);
  print([R().v, S().v, T().v, B(2).x, C(null).x]);
}
