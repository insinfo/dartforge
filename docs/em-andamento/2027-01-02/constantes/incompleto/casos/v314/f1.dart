class A { const A(); final int x = 1 ~/ 0; }
const a = A();
class B { const B(); final x = 'a'.isEmpty; }
const b = B();
enum C { a; final Object x = C.a; }
enum D { a, b; final Object x = D.b; }
enum F { a; final Object x = [1]; }
enum G { a; final Object x = (G.a, 1 ~/ 0); }
mixin M { final int q = 1; }
enum H with M { a }
mixin N { int get w => 1; final int q = 1 ~/ 0; }
enum I with N { a }
enum J { a; final int x = 1, y = 1 ~/ 0; final z = const [1, 1 ~/ 0]; }
enum K { a; int? x = 1 ~/ 0; }
enum L { a; final Object x = L.new; }
enum O { a; final int x; }
enum P { a; final x = P.values; }
enum Q { a; final x = Q.a.index; final y = P.a.index; }
const r = {I.a: 1, J.a: 2};
void main() { print(r); }
