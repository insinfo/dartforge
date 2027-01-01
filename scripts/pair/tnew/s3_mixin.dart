// @dart=3.14
class A { final int x; A(this.x); }
mixin M {}
class B extends A with M { B(super.x) : super.new(); }
class C = A with M;
class D extends C { D(super.x) : super.new(); }
void main() => print('${B(1).x} ${D(2).x}');
