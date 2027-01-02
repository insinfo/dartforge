const dynamic s = '';
int y = 1;
int f() => 1;
int g(int x) => x;
enum A<T> { a<int>(); final Object? v = const <Type>[int]; final Function h = g; }
void main() { print(A.a); print(identical(A.a, A.values[0])); }
