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
const F a1 = c; //variable
const F? a2 = c; //variable nullable
const Function a3 = c; //variable Function
const FutureOr<F> a4 = c; //variable FutureOr
const F a5 = const C(); //creation
const F a6 = C(); //creation without const
const F a7 = (c); //paren
const F a8 = true ? c : c; //conditional
const F a9 = nc ?? c; //ifnull
const F b1 = true ? inc : c; //conditional of two
const F b2 = cg; //generic call
const F b3 = x; //extension type
const Object b4 = c; //object
const dynamic b5 = c; //dynamic
const b6 = <F>[c]; //list
const b7 = <Function>[c]; //list Function
const b8 = <F>{c}; //set
const b9 = <F, int>{c: 1}; //map key
const c1 = <int, F>{1: c}; //map value
const (F,) c2 = (c,); //record
const ({F f}) c3 = (f: c); //record named
const c4 = W(c); //argument
const c5 = W.fn(c); //argument Function
const c6 = W.n(f: c); //named argument
const c7 = W.r(); //redirecting
const c8 = V(); //field
const c9 = V2(); //initializer
const d1 = V3(c); //super parameter
const d2 = <F>[if (true) c]; //if element
const d3 = <F>[if (false) c]; //if element not taken
const d4 = <F>[...[c]]; //spread
const d5 = <F>[...<C>[c]]; //spread of objects
const d6 = <Object>[c]; //list Object
const d7 = W.o(c); //argument Object
const d8 = false ? [1, c as F] : 1; //cast not taken
const d9 = c as F; //cast
const e1 = identical(c, c); //identical
const e2 = false ? W(c) : 1; //argument not taken
class W { final Object? f; const W(F this.f); const W.fn(Function this.f); const W.n({F? this.f}); const W.r() : this(c); //ctor r
  const W.o(Object this.f); const W.d([F this.f = c]); //default field
  const W.e(F g) : f = g;
}
class V { final F f = c; const V(); } //field decl
class V2 { final F f; const V2() : f = c; } //initializer decl
class V3 extends W { const V3(super.f); }
@W(c) //annotation
class An {}
enum En { a(c); const En(this.f); final F f; } //enum argument
f1([F f = c]) {} //default
f2({Function f = c}) {} //default Function
f3([Object f = c]) {} //default Object
class St { static const F s = c; } //static
class Op { const Op(); bool operator <(F f) => true; bool operator <=(Object f) => true; }
main() {
  const F l = c; //local
  F g = c; //not const
  F h = const C(); //not const of creation
  F i = C(); //not const creation
  g = true ? c : const C(); //not const conditional
  var li = <F>[c, const C()]; //not const list
  f1(c); f1(const C()); //not const argument
  var w = W(c); //not const ctor
  const Op() < c; //operator
  switch (const Op()) { case < c: break; case _: } //relational
  switch (const Op()) { case < const C(): break; case _: } //relational creation
  switch (const Op()) { case <= c: break; case _: } //relational object
  switch (c as Object) { case == c: break; case _: } //relational equal
  switch (inc as F) { case c: break; case _: } //pattern
  switch (inc as F) { case const C(): break; case _: } //pattern creation
  switch (inc as Object) { case const W(c): break; case _: } //pattern argument
  switch (<F, int>{}) { case {c: 1}: break; case _: } //map key pattern
  var m = const <F>[c]; //const list in body
  for (const F q = c; false;) {} //for
}
