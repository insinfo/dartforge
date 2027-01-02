// @dart=2.14
class C { final a; const C([this.a]); const C.n([this.a]); }
class D { D.x(); factory D() = D.x; C c() => C.new(); set s(v) => C.new(); }
void main() {}
