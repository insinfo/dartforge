class P { final Object? p; const P(this.p); }
const a = '${[1 ~/ 0]}';
const b = '${[1]}';
const c = '${P(1)}';
const d = '${[1].length}';
const e = '${identical([1], [1])}';
const f = ['${P(1 ~/ 0)}'];
class C { const C(); final Object? v = '${[1]}'; }
class D { const D(); final Object? v = '${P(1)}'; }
class E { const E(); final Object? v = '${identical([1], [1])}'; }
enum X { a; final Object? v = X.a; }
enum Y { a(1); const Y(Object? p); final Object? v = Y.a; }
enum Z { a; final Object? v = values; final int w = a.index; }
enum W { a, b; final Object? v = W2.c; }
enum W2 { c; final Object? v = W.b; }
class T1 { final int x = 1; const T1(this.x); }
const t1 = T1(2);
enum F1 { a(1); final Object? v = 1 ~/ 0; }
enum F2 { a; factory F2.n() => a; final Object? v = 1 ~/ 0; }
enum F3 { a, b.n(); const F3.n(); final Object? v = 1 ~/ 0; }
enum F4<T> { a<int>(); final Object? v = T; final List<T> w = [1 as dynamic]; }
void main() {}
