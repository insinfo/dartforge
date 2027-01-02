// @dart=2.14
class C { final a; const C([this.a]); const C.n([this.a]); }
var g = () { @C.new() var x = 1; };
void main() {}
