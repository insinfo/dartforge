// Constructors reached through long chains of named mixin applications:
// 70 of them to the class that declares the constructor, and 17 under a
// class with an implicit constructor or a super parameter.
class A0 {
  final int v;
  A0(this.v);
}

mixin M {}

class A1 = A0 with M;
class A2 = A1 with M;
class A3 = A2 with M;
class A4 = A3 with M;
class A5 = A4 with M;
class A6 = A5 with M;
class A7 = A6 with M;
class A8 = A7 with M;
class A9 = A8 with M;
class A10 = A9 with M;
class A11 = A10 with M;
class A12 = A11 with M;
class A13 = A12 with M;
class A14 = A13 with M;
class A15 = A14 with M;
class A16 = A15 with M;
class A17 = A16 with M;
class A18 = A17 with M;
class A19 = A18 with M;
class A20 = A19 with M;
class A21 = A20 with M;
class A22 = A21 with M;
class A23 = A22 with M;
class A24 = A23 with M;
class A25 = A24 with M;
class A26 = A25 with M;
class A27 = A26 with M;
class A28 = A27 with M;
class A29 = A28 with M;
class A30 = A29 with M;
class A31 = A30 with M;
class A32 = A31 with M;
class A33 = A32 with M;
class A34 = A33 with M;
class A35 = A34 with M;
class A36 = A35 with M;
class A37 = A36 with M;
class A38 = A37 with M;
class A39 = A38 with M;
class A40 = A39 with M;
class A41 = A40 with M;
class A42 = A41 with M;
class A43 = A42 with M;
class A44 = A43 with M;
class A45 = A44 with M;
class A46 = A45 with M;
class A47 = A46 with M;
class A48 = A47 with M;
class A49 = A48 with M;
class A50 = A49 with M;
class A51 = A50 with M;
class A52 = A51 with M;
class A53 = A52 with M;
class A54 = A53 with M;
class A55 = A54 with M;
class A56 = A55 with M;
class A57 = A56 with M;
class A58 = A57 with M;
class A59 = A58 with M;
class A60 = A59 with M;
class A61 = A60 with M;
class A62 = A61 with M;
class A63 = A62 with M;
class A64 = A63 with M;
class A65 = A64 with M;
class A66 = A65 with M;
class A67 = A66 with M;
class A68 = A67 with M;
class A69 = A68 with M;
class A70 = A69 with M;

class B0 {}

class B1 = B0 with M;
class B2 = B1 with M;
class B3 = B2 with M;
class B4 = B3 with M;
class B5 = B4 with M;
class B6 = B5 with M;
class B7 = B6 with M;
class B8 = B7 with M;
class B9 = B8 with M;
class B10 = B9 with M;
class B11 = B10 with M;
class B12 = B11 with M;
class B13 = B12 with M;
class B14 = B13 with M;
class B15 = B14 with M;
class B16 = B15 with M;
class B17 = B16 with M;

class C extends B17 {}

class D0 {
  final int x;
  D0(this.x);
}

class D1 = D0 with M;
class D2 = D1 with M;
class D3 = D2 with M;
class D4 = D3 with M;
class D5 = D4 with M;
class D6 = D5 with M;
class D7 = D6 with M;
class D8 = D7 with M;
class D9 = D8 with M;
class D10 = D9 with M;
class D11 = D10 with M;
class D12 = D11 with M;
class D13 = D12 with M;
class D14 = D13 with M;
class D15 = D14 with M;
class D16 = D15 with M;
class D17 = D16 with M;

class E extends D17 {
  E(super.x);
}

void main() {
  print(A70(7).v);
  Object c = C();
  print(c is B0);
  print(E(4).x);
}
