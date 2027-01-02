// @dart=2.14
class C { final a; const C([this.a]); const C.n([this.a]); }
void f() => print(() { void g([c = const C.new()]) {} });
void main() {}
