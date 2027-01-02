// @dart=2.14
class C { final a; const C([this.a]); const C.n([this.a]); }
class D extends C { D() : super(C.new()); D.b() : this.c(C.new()); D.c(x); }
void main() {}
