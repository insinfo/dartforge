import 'dart:async';
typedef F = int Function(int);
int inc(int x) => x + 1;
class C { const C(); int call(int x) => x; }
class Cg { const Cg(); T call<T>(T x) => x; }
extension type const X(int i) { int call(int x) => x; }
const c = C();
const cg = Cg();
const x = X(1);
const F? n = null;
const C? nc = null;
const F a1 = c;
const F? a2 = c;
const Function a3 = c;
const FutureOr<F> a4 = c;
const F a5 = const C();
const F a6 = C();
const F a7 = (c);
const F a8 = true ? c : c;
const F a9 = nc ?? c;
const F b1 = true ? inc : c;
const F b2 = cg;
const F b3 = x;
const b6 = <F>[c];
const b7 = <Function>[c];
const b8 = <F>{c};
const b9 = <F, int>{c: 1};
const c1 = <int, F>{1: c};
const (F,) c2 = (c,);
const ({F f}) c3 = (f: c);
const c4 = W(c);
const c5 = W.fn(c);
const c6 = W.n(f: c);
const c7 = W.r();
const c8 = V();
const c9 = V2();
const d1 = V3(c);
const d2 = <F>[if (true) c];
const d4 = <F>[...[c]];
const d5 = <F>[...<C>[c]];
const d9 = c as F;
class W { final Object? f; const W(F this.f); const W.fn(Function this.f); const W.n({F? this.f}); const W.r() : this(c);
  const W.o(Object this.f); const W.d([F this.f = c]);
  const W.e(F g) : f = g;
}
class V { final F f = c; const V(); }
class V2 { final F f; const V2() : f = c; }
class V3 extends W { const V3(super.f); }
@W(c)
class An {}
enum En { a(c); const En(this.f); final F f; }
f1([F f = c]) {}
f2({Function f = c}) {}
class St { static const F s = c; }
class Op { const Op(); bool operator <(F f) => true; bool operator <=(Object f) => true; }
main() {
  const F l = c;
  switch (const Op()) { case < c: break; case _: }
  switch (const Op()) { case < const C(): break; case _: }
  switch (inc as Object) { case const W(c): break; case _: }
  var m = const <F>[c];
  for (const F q = c; false;) {}
}
