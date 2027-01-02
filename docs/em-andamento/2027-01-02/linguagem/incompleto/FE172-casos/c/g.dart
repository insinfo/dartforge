const dynamic s = '';
int y = 1;
class Q {}
mixin M { final int w = s; }
Object? f() => 1;
enum A<T> { a<int>(); final T v = s; }
void main() { print(A.a); print(identical(A.a, A.values[0])); }
