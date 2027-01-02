const dynamic s = '';
int y = 1;
int f() => 1;
int g(int x) => x;
enum A { a; final Object? v = B.b; }
enum B { b; final Object? v = 3; }
void main() { print(A.a); print(identical(A.a, A.values[0])); }
