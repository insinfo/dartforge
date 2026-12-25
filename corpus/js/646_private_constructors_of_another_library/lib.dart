mixin M {}

class A {
  final int v;
  A._(this.v);
  A.open(this.v);
  static A Function(int) get made => A._;
}

class D = A with M;

class Own extends D {
  Own(int v) : super._(v);
  Own._(int v) : super.open(v);
}

final A Function(int) torn = D._;
