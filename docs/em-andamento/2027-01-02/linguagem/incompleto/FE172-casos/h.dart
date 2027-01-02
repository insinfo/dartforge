int y = 1;
class Q {}
class A { const A(); late final Object? v = 1 ~/ 0; }
const a = A();
class B { const B(int p); final int v = '' as dynamic; }
const dynamic s = '';
const b = B(s);
class C { const C(int p); final Object? v = 1 ~/ 0; }
const c = C(s);
class D { const D(); const D.n() : this(); final Object? v = 1 ~/ 0; }
const d = D.n();
class E { const E(); const E.n() : this(); final Object? v = [y]; }
const e = E.n();
const e2 = [E()];
class F { const F(); final Object? v = [Q()]; final Object? w = 1 ~/ 0; }
const f = F();
class G { const G(); final Object? w = 1 ~/ 0; final Object? v = [Q()]; }
const g = G();
class H { const H(); final int w = s; final Object? v = [Q()]; }
const h = H();
class I { const I(); final Object? v = [Q()]; final int w = s; }
const i = I();
class J<T> { const J(); final T w = 1 as dynamic; final Object? v = [Q()]; }
const j = J<String>();
class K extends C { const K() : super(1); }
const k = K();
class L extends E { const L(); }
const l = L();
class M { const M(); final Object? v = [1]; }
const m = M();
const m2 = identical(M(), M()) ? 1 : 1 ~/ 0;
const m3 = {M(), M()};
@M() @C(1) @E() class N {}
void z([Object? o = const C(1), Object? n = const E()]) {}
Object? w1 = const C(1);
Object? w2 = const E();
Object? w3 = const [E(), C(1)];
enum O { a, b, c(); const O(); final Object? v = [Q()]; }
enum P { a, b; final Object? v = [1 ~/ 0]; static const t = a; static const u = [P.a]; }
const p = P.a;
const pv = P.values;
enum R { a, b(); const R(); final Object? v = y; }
const r = R.a;
enum S { a; final int v = s; }
enum T<X> { a<int>(); final X v = s; }
enum U { a.n(); const U(); const U.n() : this(); final Object? v = 1 ~/ 0; }
void main() { switch (1 as dynamic) { case const C(1): case const E(): } }
