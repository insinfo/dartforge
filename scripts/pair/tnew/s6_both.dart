// @dart=3.14
class A { final int x, z; A(this.x, this.z); }
class B extends A { B(super.x) : super.new(3); }
void main() => print(B(1));
