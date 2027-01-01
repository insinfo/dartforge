// `super([])` through 18 named mixin applications infers the list against
// the forwarded constructor's `List<int>` (FE111: a fixed 16 steps lost the
// signature).

mixin M {}
class A0 { final List<int> x; A0(this.x); }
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
class D extends A18 { D() : super([]); }
void main() {
  final Object x = D().x;
  print(x is List<int>);
  print(x is List<String>);
}
