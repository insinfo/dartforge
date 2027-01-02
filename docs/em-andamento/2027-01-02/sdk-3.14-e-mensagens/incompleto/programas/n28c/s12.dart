// @dart=2.14
class C { final a; const C([this.a]); const C.n([this.a]); }
typedef F = void Function(); var g = <C>[C.new(), new C.new()];
void main() {}
