const dynamic s = '';
int y = 1;
int f() => 1;
int g(int x) => x;
enum A { a; factory A.n() => a; final int v = s; }
void main() { print(A.a); print(identical(A.a, A.values[0])); }
