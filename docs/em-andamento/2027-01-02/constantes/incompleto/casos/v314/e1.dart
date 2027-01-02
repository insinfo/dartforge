enum A1 { a; final int x = 1 ~/ 0; }
enum A2 { a, b; final x = 'a'.isEmpty; }
enum A3 { a(); const A3(); final int x = 1 ~/ 0; }
enum A4 { a; late final int x = 1 ~/ 0; }
enum A5 { a; static final int x = 1 ~/ 0; }
enum A6 { a.n(); const A6.n(); final int x = 1 ~/ 0; }
mixin M7 { int get q => 1; }
enum A7 with M7 { a; final Object x = const [1, 2], y = [1 ~/ 0]; }
enum A8<T> { a<int>(); final Object x = 1 ~/ 0; }
enum A9 { a; final int x = 1 ~/ 0; factory A9.f() => a; }
enum B1 { a; final dynamic x = 'a', y = null; int get z => 1; }
enum B2 { a; final List<int> x = const <dynamic>[1] as List<int>; }
enum B3 { a; final int x = ('a' as dynamic); }
enum B4 { a, b; final int x = 1; static const c = {a: 1, b: 2}; static const d = {a, a}; }
void main() { print([A4.a, A5.a, B1.a]); }
