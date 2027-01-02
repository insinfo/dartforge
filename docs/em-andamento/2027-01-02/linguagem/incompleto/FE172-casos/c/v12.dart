const dynamic s = '';
int y = 1;
int f() => 1;
int g(int x) => x;
enum A { a; final double v = 1; final num w = 1 + 2.5; }
void main() { print(A.a); print(identical(A.a, A.values[0])); }
