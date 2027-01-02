// @dart=2.14
class C { final a; const C([this.a]); const C.n([this.a]); }
mixin M { C c = C.new(); } extension E on int { C get c => C.new(); static C d = C.new(); }
void main() {}
