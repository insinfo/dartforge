// @dart=2.14
class C { final a; const C([this.a]); const C.n([this.a]); }
class D { final x = const C.new(); static const y = C.new(); }
void main() {}
