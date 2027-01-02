// @dart=2.14
class C { final a; const C([this.a]); const C.n([this.a]); }
@C(C.new()) class D { @C(C.new()) int x = 1; }
void main() {}
