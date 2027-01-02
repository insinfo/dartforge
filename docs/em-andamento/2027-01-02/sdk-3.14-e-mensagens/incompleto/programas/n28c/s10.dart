// @dart=2.14
class C { final a; const C([this.a]); const C.n([this.a]); }
class D { final c; D([this.c = const C.new()]); }
void main() {}
