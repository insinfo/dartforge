// @dart=2.14
class C { final a; const C([this.a]); const C.n([this.a]); }
C get g => C.new(); int y = switchy(C.new()); int switchy(x) => 1;
void main() {}
