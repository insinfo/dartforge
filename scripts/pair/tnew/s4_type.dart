// @dart=3.14
class A { final int x; A(this.x); }
class B extends A { B(String super.x) : super.new(); }
void main() => print(B('a'));
