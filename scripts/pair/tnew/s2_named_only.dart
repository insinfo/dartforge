// @dart=3.14
class A { final int x; A.n(this.x); }
class B extends A { B(super.x) : super.new(); }
void main() => print(B(1));
