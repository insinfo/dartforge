const dynamic s = '';
int y = 1;
class Q {}
mixin M { final int w = s; }
Object? f() => 1;
enum A { a; final Object? v = const Object(); }
void main() { print(A.a); print(identical(A.a, A.values[0])); }
