// An optional `super.x` takes the default written 34 constructors up
// (FE111: a fixed length of 32 lost it, a false error in the analysis and
// `null` in JS).

class A0 { int x; A0([this.x = 7]); }
class A1 extends A0 { A1([super.x]); }
class A2 extends A1 { A2([super.x]); }
class A3 extends A2 { A3([super.x]); }
class A4 extends A3 { A4([super.x]); }
class A5 extends A4 { A5([super.x]); }
class A6 extends A5 { A6([super.x]); }
class A7 extends A6 { A7([super.x]); }
class A8 extends A7 { A8([super.x]); }
class A9 extends A8 { A9([super.x]); }
class A10 extends A9 { A10([super.x]); }
class A11 extends A10 { A11([super.x]); }
class A12 extends A11 { A12([super.x]); }
class A13 extends A12 { A13([super.x]); }
class A14 extends A13 { A14([super.x]); }
class A15 extends A14 { A15([super.x]); }
class A16 extends A15 { A16([super.x]); }
class A17 extends A16 { A17([super.x]); }
class A18 extends A17 { A18([super.x]); }
class A19 extends A18 { A19([super.x]); }
class A20 extends A19 { A20([super.x]); }
class A21 extends A20 { A21([super.x]); }
class A22 extends A21 { A22([super.x]); }
class A23 extends A22 { A23([super.x]); }
class A24 extends A23 { A24([super.x]); }
class A25 extends A24 { A25([super.x]); }
class A26 extends A25 { A26([super.x]); }
class A27 extends A26 { A27([super.x]); }
class A28 extends A27 { A28([super.x]); }
class A29 extends A28 { A29([super.x]); }
class A30 extends A29 { A30([super.x]); }
class A31 extends A30 { A31([super.x]); }
class A32 extends A31 { A32([super.x]); }
class A33 extends A32 { A33([super.x]); }
class A34 extends A33 { A34([super.x]); }
void main() { print(A34().x); print(A34(3).x); }
