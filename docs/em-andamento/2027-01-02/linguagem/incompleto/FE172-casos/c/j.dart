const dynamic s = '';
int y = 1;
class Q {}
mixin M { final int w = s; }
Object? f() => 1;
enum A { a; const A(); final Object? v = 1 ~/ 0; }
void main() { print(A.a); print(identical(A.a, A.values[0])); }
