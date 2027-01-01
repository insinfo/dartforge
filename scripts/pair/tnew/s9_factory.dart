// @dart=3.14
class A { A.r(); factory A(int x) => A.r(); }
class B extends A { B(super.x) : super.new(); }
void main() => print(B(1));
