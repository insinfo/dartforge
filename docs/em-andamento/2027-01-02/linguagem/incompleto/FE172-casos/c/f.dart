const dynamic s = '';
int y = 1;
class Q {}
mixin M { final int w = s; }
Object? f() => 1;
enum A with M { a; }
void main() { print(A.a); print(identical(A.a, A.values[0])); }
