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
const Object b4 = c;
const dynamic b5 = c;
const d3 = <F>[if (false) c];
const d6 = <Object>[c];
const d7 = W.o(c);
const d8 = false ? [1, c as F] : 1;
const e1 = identical(c, c);
const e2 = false ? W(c) : 1;
class W { final Object? f; const W(F this.f); const W.fn(Function this.f); const W.n({F? this.f}); const W.r() : this(c);
  const W.o(Object this.f);
  const W.e(F g) : f = g;
}
class V { final F f = c; const V(); }
class V2 { final F f; const V2() : f = c; }
class V3 extends W { const V3(super.f); }
class An {}
f1([F f = inc]) {} f3([Object f = c]) {}
class Op { const Op(); bool operator <(F f) => true; bool operator <=(Object f) => true; }
main() {
  F g = c;
  F h = const C();
  F i = C();
  g = true ? c : const C();
  var li = <F>[c, const C()];
  f1(c); f1(const C());
  var w = W(c);
  const Op() < c;
  switch (const Op()) { case <= c: break; case _: }
  switch (c as Object) { case == c: break; case _: }
  switch (inc as F) { case c: break; case _: }
  switch (inc as F) { case const C(): break; case _: }
  switch (<F, int>{}) { case {c: 1}: break; case _: }
}
