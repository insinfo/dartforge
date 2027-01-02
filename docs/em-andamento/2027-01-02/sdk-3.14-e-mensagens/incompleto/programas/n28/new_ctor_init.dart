// @dart=2.14
class C {}
class D { C c; D() : c = C.new() { }
 D.b() : c = C() { C.new(); } }
void main() {}
