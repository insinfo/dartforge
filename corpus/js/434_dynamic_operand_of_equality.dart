// sdk-3.14: erro-de-compilacao
// The front end before 3.14 compares an override of `operator ==(dynamic)` with
// `Object` as the operand, in every form of inheritance; the analyzer refuses
// these.
class A {
  final int n;
  A(this.n);

  @override
  bool operator ==(dynamic other) => other is A && other.n == n;

  @override
  int get hashCode => n;
}

class B extends A {
  B(super.n);

  @override
  bool operator ==(Object other) => other is B && super == other;

  @override
  int get hashCode => super.hashCode + 1;
}

class Between extends A {
  Between(super.n);
}

class C extends Between {
  C(super.n);

  @override
  bool operator ==(Object other) => other is C;

  @override
  int get hashCode => 7;
}

class D implements A {
  @override
  int get n => 1;

  @override
  bool operator ==(Object other) => other is A;

  @override
  int get hashCode => 1;
}

void main() {
  final Object a = A(1), b = B(1), c = C(2), d = D();
  print([a == A(1), a == b, b == a, b == B(1), b == B(2)]);
  print([c == C(3), c == a, d == a, a == d, d == 1]);
  print({A(1), B(1), B(1), C(1), C(2)}.length);
}
