// @dart=3.14
class A { final int x; const A(this.x); }
class B extends A { const B(super.x) : super.new(); }
void main() { const b = B(7); print(b.x); }
