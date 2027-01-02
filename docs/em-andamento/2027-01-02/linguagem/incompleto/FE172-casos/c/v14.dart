const dynamic s = '';
int y = 1;
int f() => 1;
int g(int x) => x;
enum A<T extends num> { a<int>(), b<double>(); final T? v = null; final bool w = 1 is int; }
void main() { print(A.a); print(identical(A.a, A.values[0])); }
