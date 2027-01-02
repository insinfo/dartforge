// @dart=2.14
class C { final a; const C([this.a]); const C.n([this.a]); }
void f([c = C.new()]) {}
void main() {}
