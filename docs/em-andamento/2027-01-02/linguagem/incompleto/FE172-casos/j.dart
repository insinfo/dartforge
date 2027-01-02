const dynamic s = '';
int y = 1;
class Q {}
enum A { a; final int v = s; }
enum B { a; final Object? v = 1 ~/ 0; }
enum C { a; final Object? v = [Q()]; }
enum D { a, b; final Object? v = [1]; }
enum E { a; final Object? v = y; }
mixin M { final int w = s; }
enum F with M { a; }
enum G { a; final int v; const G() : v = s; }
enum H { a; final int v = 1, w = s; }
enum I<T> { a<int>(), b<String>(); final T v = s; }
enum J { a; static final int v = s; }
enum K { a; late final int v = s; }
const x = [A.a, B.a, C.a, D.a == D.b];
const z = A.a;
Object? w = const [A.a];
void main() { switch (1 as dynamic) { case A.a: case B.a: } }
