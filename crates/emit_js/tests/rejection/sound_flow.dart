// @dart=3.9
// What sound flow analysis (Dart 3.9) changes, one function per line. The comment at
// the end of a line has the language versions in which the CFE and `dart analyze` of
// 3.14.5 refuse it; a line without one is accepted in both. The test also compiles
// the file with the first line of version 3.8.
import 'dart:async';
int g() => 1;
int? gn() => 1;
Null nn() => null;
class A { int m(int x) => x; int? k(int x) => x; int f = 0; int? n; int operator [](int i) => i; void operator []=(int i, int v) {} A? get next => null; }
class C { final int? _f; final Object? _o; final Object _p; final C? _c; final Function _fn; C(this._f, this._o, this._p, this._c, this._fn); }
extension type E(int i) {}
extension type EO(int i) implements Object {}
extension type EI(int i) implements int {}
// `is`
int a01(Object o) { if (o is Object) return 1; } // 3.8
int a02() { if (g() is int) return 1; } // 3.8
int a03(int x) { final int q; if (x is! int) {} else { q = 1; } return q; } // 3.8
int a04() { int q; if (g() is! int) {} else { q = 1; } return q; } // 3.8
int a05(int x) { int q; if (x is Null) {} else { q = 1; } return q; } // 3.8
int a06(Null n) { int q; if (n is int) {} else { q = 1; } return q; } // 3.8
int a07(Null n) { int q; if (n is! int) { q = 1; } return q; } // 3.8
int a08() { int q; if (g() is Null) {} else { q = 1; } return q; } // 3.8
int a09(Object x) { void w() { x = 1; } w(); if (x is Object) return 1; } // 3.8 3.9
int a10(int x) { if (x is num) return 1; } // 3.8
int a11(int? x) { if (x is num?) return 1; } // 3.8
int a12<T extends int>(T x) { if (x is int) return 1; } // 3.8
int a13(dynamic d) { if (d is Object?) return 1; } // 3.8
int a14(FutureOr<int> x) { if (x is Future<int>) return 1; if (x is int) return 2; } // 3.8
int a15(int? x) { if (x is int) return 1; if (x is Null) return 2; } // 3.8
int a16(C c) { if (c._p is Object) return 1; } // 3.8
int a17(C c) { if (c._f is int) return 1; if (c._f is Null) return 2; } // 3.8
int a18(C c) { if (c._f is int?) return 1; } // 3.8
int a19(E e) { if (e is E) return 1; } // 3.8
int a20(E e) { int q; if (e is Null) {} else { q = 1; } return q; } // 3.8 3.9
int a21(EO e) { int q; if (e is Null) {} else { q = 1; } return q; } // 3.8
int a22(EI e) { if (e is int) return 1; } // 3.8
int a23(Object x) { int q; if (x is int || x is Object) { q = 1; } return q; } // 3.8
int a24(int x) { int q; bool b = x is int; if (b) q = 1; return q; } // 3.8
int a25(int x) { int q; x is int ? q = 1 : 0; return q; } // 3.8
int a26(int x) { int q; x is! int || (q = 1) > 0; return q; } // 3.8
int a27(int x) { while (x is int) { } } // 3.8
int a28(num x) { if (x is int) return 1; if (x is num) return 2; } // 3.8
int a29(int x) { int q; if (x is int?) q = 1; return q; } // 3.8
int a30(Object? x) { if (x is dynamic) return 1; } // 3.8
int a31(Never? x) { int q; if (x is int) {} else { q = 1; } return q; } // 3.8
int a32(Null n) { if (n is Null) return 1; } // 3.8
int a33(Null n) { if (n is int?) return 1; } // 3.8
int a34<T extends Object>(T x) { int q; if (x is Null) {} else { q = 1; } return q; } // 3.8
int a35<T extends Object?>(T x) { int q; if (x is Null) {} else { q = 1; } return q; } // 3.8 3.9
int a36(List<int> x) { if (x is List<num>) return 1; } // 3.8
int a37(int x) { assert(x is int); } // 3.8 3.9
int a38(int x) { int q; if (x is int) q = 1; return q; } // 3.8
int a39(int x) { final int q; if (x is! int) q = 1; q = 2; return q; } // 3.8
int a40(num x) { int q; if (x is! int) return 0; if (x is num) q = 1; return q; } // 3.8
int a41(int x) { int q; if (x is String) {} else { q = 1; } return q; } // 3.8 3.9
// `as`
int b01(int x) { x as Null; } // 3.8
int b02(Null n) { n as int; } // 3.8
int b03(int? x) { x as Null; } // 3.8 3.9
int b04() { g() as Null; } // 3.8
int b05(E x) { x as Null; } // 3.8 3.9
int b06(EO x) { x as Null; } // 3.8
int b07() { var (x as Null) = 1; } // 3.8
int b08() { var (x as int) = null; } // 3.8
int b09(Object? x) { x as int; } // 3.8 3.9
int b10(Never? x) { x as int; } // 3.8
int b11(int x) { int q; x as Null; return q; } // 3.8 3.9
int b12(int x) { int q; if ((x as Null) == null) {} return q; } // 3.8 3.9
int b13<T extends Object>(T x) { x as Null; } // 3.8
int b14(dynamic x) { x as Null; } // 3.8 3.9
// `??` and `??=`
int c01(int x) { final int q; x ?? (q = 1); q = 2; return q; } // 3.8
int c02() { final int q; g() ?? (q = 1); q = 2; return q; } // 3.8
int c03(C c) { final int q; c._p ?? (q = 1); q = 2; return q; } // 3.8
int c04() { int q; null ?? (q = 1); return q; }
int c05(Null n) { int q; n ?? (q = 1); return q; }
int c06<T extends Object>(T x) { final int q; x ?? (q = 1); q = 2; return q; } // 3.8
int c07<T extends Object?>(T x) { final int q; x ?? (q = 1); q = 2; return q; } // 3.8 3.9
int c08(int x) { final int q; x ??= (q = 1); q = 2; return q; } // 3.8
int c09(A a) { final int q; a.f ??= (q = 1); q = 2; return q; } // 3.8
int c10(A a) { final int q; a[0] ??= (q = 1); q = 2; return q; } // 3.8
int c11(A a) { final int q; a.n ??= (q = 1); q = 2; return q; } // 3.8 3.9
int c12(EO x) { final int q; x ?? (q = 1); q = 2; return q; } // 3.8
int c13(E x) { final int q; x ?? (q = 1); q = 2; return q; } // 3.8 3.9
int c14(int? x) { final int q; if (x == null) return 0; x ?? (q = 1); q = 2; return q; } // 3.8
bool c15(Object x) { if (x is int) { x ??= 's'; return x.isEven; } return true; } // 3.8
int c16(Null n) { int q; n ??= (() { q = 1; return null; })(); return 1; }
int c17(int x) { x ?? (throw 1); } // 3.8 3.9
int c18(Object x) { final int q; (x as int) ?? (q = 1); q = 2; return x + q; } // 3.8
int c19(C c) { final int q; if (c._f == null) return 0; c._f ?? (q = 1); q = 2; return q; } // 3.8
int c20(int x) { final int q; (x) ?? (q = 1); q = 2; return q; } // 3.8
int c21(Null n) { int q; n ??= (q = 1) as dynamic; return q; }
int c22(int x) { final int q; super_ ??= (q = 1); q = 2; return q; } // 3.8
int super_ = 1;
// `?.`
int d01(String s) { int q; s?.substring(q = 1); return q; } // 3.8
int d02(String s) { int q; s?..substring(q = 1); return q; } // 3.8
int d03(String s) { int q; s?[q = 1]; return q; } // 3.8
int d04(Null n) { final int q; n?.foo(q = 1); q = 2; return q; }
int d05(C c) { if (c._f != null) { c?._f.isEven; } return 1; } // 3.8
int d06(C? c) { if (c?._f != null) { return c._f.isEven ? 1 : 0; } return 1; } // 3.8 3.9
int d07(C c) { if (c?._f != null) { return c._f.isEven ? 1 : 0; } return 1; } // 3.8 3.9
int d08(A a) { int q; a?.k(q = 1)?.gcd(2); return q; } // 3.8
int d09(A a) { int q; a?.k(1)?.gcd(q = 2); return q; } // 3.8 3.9
int d10(A a) { int q; a?.f = (q = 1); return q; } // 3.8
int d11(A a) { int q; a?.f += (q = 1); return q; } // 3.8
int d12(A a) { final int q; a?.f ??= (q = 1); q = 2; return q; } // 3.8
int d13(A a) { int q; a?.n ??= (q = 1); return q; } // 3.8 3.9
int d14(int Function(int) f) { int q; f?.call(q = 1); return q; } // 3.8
int d15(A a) { int q; a?[q = 1] = 2; return q; } // 3.8
int d16(A a) { int q; a?..m(q = 1)..f = 2; return q; } // 3.8
int d17(A a) { int q; a?..f = (q = 2); return q; } // 3.8
int d18(A? a) { int q; a?.m(q = 1); return q; } // 3.8 3.9
int d19<T extends A>(T a) { int q; a?.m(q = 1); return q; } // 3.8
int d20(A a) { int q; a?.next?.m(q = 1); return q; } // 3.8 3.9
int d21(A a) { int q; (a)?.m(q = 1); return q; } // 3.8
int d22(A? a) { int q; if (a == null) return 0; a?.m(q = 1); return q; } // 3.8
int d23(C c) { int q; c._p?.toString().substring(q = 1); return q; } // 3.8
int d24(C? c) { if (c == null) return 0; if (c._c != null) { c?._c._f; } return 1; } // 3.8
int d25(C? c) { if (c?._c != null) { c?._c._f; } return 1; } // 3.8 3.9
int d26(C c) { c?._f!; return c._f.isEven ? 1 : 0; } // 3.8
int d27(C? c) { c?._f!.isEven; c!; return c._f.isEven ? 1 : 0; } // 3.8 3.9
int d28(C? c) { if (c?._f is int) { return c._f + 1; } return 1; } // 3.8 3.9
int d29(C c) { c?.._f!.isEven.._f.isEven; return c._f.isEven ? 1 : 0; } // 3.8
int d30(C? c) { c?.._f!.isEven.._f.isEven; return 1; }
int d31(C c) { if (c._c != null) { c._c?._f; if (c._c?._f != null) return c._c._f; } return 1; } // 3.8 3.9
int d32(A a) { A? z; z = a; int q; z?.next; z?.m(q = 1); return q; } // 3.8
int d33(A a) { a?.m(throw 1); } // 3.8
int d34(A? a) { a?.m(throw 1); } // 3.8 3.9
int d35(A a) { (a?.next)!; final int q; a?.next ?? (q = 1); q = 2; return q; } // 3.8 3.9
int d36(C c) { if (c._f == null) return 0; return c?._f; } // 3.8 3.9
int d37(C? c) { if (c == null || c._f == null) return 0; return c?._f.abs(); } // 3.8 3.9
int d38(C? c) { c?._f!; if (c != null) return c._f; return 1; } // 3.8 3.9
int d39(C? c) { if (c != null && c._f != null) { c = C(1, 1, 1, null, g); c?._f.isEven; } return 1; } // 3.8 3.9
// `==`
int e01(C c) { if (c._o is Null) { if (c._o == null) return 1; } else { return 2; } }
int e02(int x, Null n) { int q; if (x == n) {} else { q = 1; } return q; } // 3.8
int e03(int x, Null n) { int q; if (n != x) { q = 1; } return q; } // 3.8
int e04(int x, Never? n) { int q; if (x == n) {} else { q = 1; } return q; } // 3.8
int e05(int x) { int q; if (x == null) {} else { q = 1; } return q; } // 3.8
int e06(E x) { int q; if (x == null) {} else { q = 1; } return q; } // 3.8 3.9
int e07(EO x) { int q; if (x == null) {} else { q = 1; } return q; } // 3.8
int e08(C c) { int q; if (c._f == null) return 0; if (c._f == null) {} else { q = 1; } return q; } // 3.8
int e09() { int q; if (g() == null) {} else { q = 1; } return q; } // 3.8
int e10(Null n) { int q; if (n == null) { q = 1; } return q; }
int e11(C c) { if (c._o is int) { c._o.isEven; if (c._o != null) return c._o.abs(); } return 1; }
int e12(C c) { if (c._o is int) { c._o!; return c._o.abs(); } return 1; }
int e13(C c) { if (c._o is int?) { c._o!; return c._o.abs(); } return 1; }
int e14(C c) { if (c._o is int?) { c._o ?? (throw 1); return c._o.abs(); } return 1; }
int e15<T extends Object>(T x) { int q; if (x == null) {} else { q = 1; } return q; } // 3.8
// Patterns
int f01(int x) { int q; if (x case null) {} else { q = 1; } return q; } // 3.8
int f02(int x) { int q; if (x case == null) {} else { q = 1; } return q; } // 3.8
int f03(int x) { int q; if (x case != null) { q = 1; } return q; } // 3.8
int f04(int x) { int q; if (x case var y?) { q = 1; } return q; } // 3.8
int f05(int x) { int q; if (x case Null _) {} else { q = 1; } return q; } // 3.8
int f06(Null x) { int q; if (x case int _) {} else { q = 1; } return q; } // 3.8
int f07(Null x) { int q; if (x case 1) {} else { q = 1; } return q; } // 3.8
int f08(Null x) { int q; if (x case == 1) {} else { q = 1; } return q; } // 3.8
int f09(Null x) { int q; if (x case != 1) { q = 1; } return q; } // 3.8
int f10(Null x) { int q; if (x case [...]) {} else { q = 1; } return q; } // 3.8
int f11(Null x) { int q; if (x case {1: _}) {} else { q = 1; } return q; } // 3.8
int f12(Null x) { int q; if (x case int(isEven: _)) {} else { q = 1; } return q; } // 3.8
int f13(Null x) { int q; if (x case (int _, int _)) {} else { q = 1; } return q; } // 3.8
int f14(Null x) { int q; if (x case int y) {} else { q = 1; } return q; } // 3.8
int f15(Null x) { int q; if (x case _?) {} else { q = 1; } return q; }
int f16(Null x) { int q; if (x case null) { q = 1; } return q; }
int f17(int x) { int q; switch (x) { case null: break; default: q = 1; } return q; } // 3.8
int f18(int x) { switch (x) { case != null: return 1; } } // 3.8
int f19(int x) { int q; final r = switch (x) { null => 0, _ => q = 1 }; return q; } // 3.8
int f20(int x) { int q; switch (x) { case int _?: q = 1; } return q; } // 3.8
int f21(E x) { int q; if (x case Null _) {} else { q = 1; } return q; } // 3.8 3.9
int f22(EO x) { int q; if (x case Null _) {} else { q = 1; } return q; } // 3.8
int f23(EO x) { int q; if (x case var y?) { q = 1; } return q; } // 3.8
int f24(E x) { int q; if (x case var y?) { q = 1; } return q; } // 3.8 3.9
int f25(int? x) { int q; switch (x) { case int _: q = 1; case null: q = 2; } return q; }
int f26(Object? x) { if (x case null) return 1; else if (x case Object _) return 2; }
int f27((int, int) x) { int q; if (x case (null, _)) {} else { q = 1; } return q; } // 3.8
int f28((int, int) x) { int q; if (x case (_?, _)) { q = 1; } return q; } // 3.8
int f29(int x) { int q; if (x case _ as Null) {} q = 1; return q; }
int f30(int x) { int q; if (x case (_ && null)) {} else { q = 1; } return q; } // 3.8
int f31(int x) { int q; if (x case (null || _)) { q = 1; } return q; }
int f32(int x) { if (x case null || 1) {} else { return 1; } } // 3.8 3.9
int f33(List<int> x) { int q; if (x case [null]) {} else { q = 1; } return q; } // 3.8
int f34(List<int> x) { int q; if (x case [...]) { q = 1; } return q; }
int f35(int x) { int q; const Null k = null; if (x case k) {} else { q = 1; } return q; } // 3.8
int f36(int x) { int q; for (final (y as Null) in [x]) { q = 1; } return 1; }
int f37(FutureOr<int> x) { int q; if (x case Null _) {} else { q = 1; } return q; } // 3.8
int f38(Object x) { switch (x) { case Object _: return 1; } }
int f39(Object? x) { int q; if (x case String? y) { if (y case null) {} else { y.length; } q = 1; } else { q = 2; } return q; }
// Map entries and collections
int j01(Null n) { final int q; <int, int>{?n: q = 1}; q = 2; return q; } // 3.8
int j02(int? n) { final int q; <int, int>{?n: q = 1}; q = 2; return q; } // 3.8 3.9
int j03(int n) { int q; <int, int>{?n: q = 1}; return q; }
int j04() { final int q; <int, int>{?null: q = 1}; q = 2; return q; } // 3.8
int j05(int? n) { <int, int>{?n: n.abs()}; return 1; }
int j06(int n) { int q; [if (n is int) q = 1]; return q; } // 3.8
int j07(int n) { int q; [if (n case null) 1 else q = 1]; return q; } // 3.8
int j08(Null n) { <int, int>{?n: throw 1}; } // 3.8 3.9
// Tested types after a write
void g01(Object o) { Object x = o; if (x is int) { x = 's'; x = 1; x.isEven; } } // 3.8
void g02(Object o) { Object x = o; if (x is int) { x = 's'; } x = 1; x.isEven; }
void g03(Object o) { Object x = o; if (x is int) { x = 's'; x = 1.5; if (x is double) {} x = 1; x.isEven; } } // 3.8
void g04(Object? o) { Object? x = o; if (x != null) { x = null; x = 1; x.hashCode.isEven; x.abs(); } } // 3.8 3.9
void g05(Object o) { Object x = o; if (x is num) { if (x is int) { x = 's'; x = 1; x.isEven; } } } // 3.8
void g06(Object o) { Object x = o; while (x is int) { x = 's'; x = 1; x.isEven; } } // 3.8
void g07(Object o) { Object x = o; void f() { x = 1; } if (x is int) { x = 's'; x = 1; x.isEven; } } // 3.8 3.9
void g08(Object o) { Object x = o; if (x is num) { x = 's'; x = 1; x.isEven; } } // 3.8 3.9
void g09(Object o) { Object x = o; if (x is num) { x = 's'; x = 1; x.abs(); } } // 3.8
// Mutual subtypes
void h01(Object? x) { if (x is dynamic) { x.foo; } } // 3.9
void h02(void Function() f) { if (f is dynamic Function()) { f().foo; } } // 3.9
void h03(List<dynamic> l) { if (l is List<Object?>) { l.first.foo; } } // 3.8
void h04(List<Object?> l) { if (l is List<dynamic>) { l.first.foo; } } // 3.9
void h05(List<Object?> l) { l as List<dynamic>; l.first.foo; } // 3.9
void h06(List<dynamic> l) { l as List<Object?>; l.first.foo; } // 3.8
void h07(Object? x) { x as dynamic; x.foo; } // 3.9
void h08(List<Object?> l) { switch (l) { case List<dynamic> _: l.first.foo; } } // 3.9
void h09(List<Object?> l) { if (l case List<dynamic> m) { m.first.foo; } }
void h10(Object x) { if (x is List<Object?>) { if (x is List<dynamic>) { x.first.foo; } } } // 3.9
void h11(Object x) { if (x is List<Object?>) { } if (x is List<dynamic>) {} x = <dynamic>[]; x.first.foo; }
void h12(Object x) { if (x is List<dynamic>) { } x = <Object?>[]; x.first.foo; }
void h13(Object x) { if (x is List<Object?>) { } x = <dynamic>[]; x.first.foo; } // 3.8 3.9
void h14(List<Object?> x) { if (x is List<dynamic>) { } x = <dynamic>[]; x.first.foo; } // 3.9
void h15(FutureOr<void> x) { if (x is Future<void>) return; x.foo; } // 3.8 3.9
void h16(FutureOr<Object> x) { if (x is Object) { x.foo; } } // 3.8 3.9
void h17(Object x) { if (x is FutureOr<Object>) { } x = Future<Object>.value(1); x.then((v) {}); } // 3.8 3.9
void h18(List<Object?> x) { if (x is! List<dynamic>) return; x.first.foo; } // 3.9
void h19(List<Object?> x) { if (x is List<void>) { x.first.toString(); } } // 3.8
void h20(Object? x) { if (x is void Function()) { if (x is Object? Function()) { x()?.toString(); } } } // 3.9
void h21(dynamic x) { if (x is Object?) { x.foo; } } // 3.8
void h22(dynamic x) { x as Object?; x.foo; } // 3.8
void h23<T extends dynamic>(T x) { if (x is Object?) { x.toString(); } }
// `finally`
void i01(Object x) { try { if (x is! num) return; } finally { if (x is! int) throw 1; } x = 1.5; x.abs(); }
void i02(Object x) { try { if (x is! int) return; } finally { if (x is! num) throw 1; } x = 1.5; x.abs(); }
void i03(Object x) { try { if (x is! int) return; } finally { if (x is! num) throw 1; } x.isEven; }
void i04(Object x) { try { if (x is! num) return; } finally { if (x is! int) throw 1; } x.isEven; }
void i05(Object x) { try { if (x is! num) return; } finally { if (x is! Comparable<num>) throw 1; } x.abs(); }
void i06(Object x) { try { if (x is! Comparable<num>) return; } finally { if (x is! num) throw 1; } x.abs(); }
void i07(Object x) { try { if (x is! List<int>) return; } finally { if (x is! Iterable<num>) throw 1; } x = <num>[]; x.length; }
void i08(List<Object?> x) { try { if (x is! List<dynamic>) return; } finally { if (x is! List<Object?>) throw 1; } x.first.foo; } // 3.9
void i09(Object x) { try { if (x is! int) return; } finally { if (x is! String) throw 1; } x.isEven; } // 3.8
void i10(Object x) { try { if (x is! int) return; } finally { if (x is! String) throw 1; } x.length; } // 3.9
void i11(C c) { try { if (c._o is! int) return; } finally { if (c._o is! String) throw 1; } c._o.isEven; } // 3.8
void i12(C c) { try { if (c._o is! int) return; } finally { if (c._o is! String) throw 1; } c._o.length; } // 3.9
// Conditions kept in variables, loops, closures
int k01(int x) { int q; x!; if (x!= null) q = 1; return q; } // 3.8
int k02(int x) { for (; x is int;) {} } // 3.8
int k03(int x) { do {} while (x is int); } // 3.8
int k04(int x) { int q; final b = x == null; if (!b) q = 1; return q; } // 3.8
int k05(int x) { int q; final b = x != null; if (b) q = 1; return q; } // 3.8
int k06(int x) { int q; final b = x is int; if (b) { q = 1; } return q; } // 3.8
int k07(int x) => switch (x is int) { true => 1, false => 2 };
bool k08(Object x) { final b = x is Object; if (b) { return true; } } // 3.8
int k09(int x) { int q; try { x ?? (throw 1); q = 1; } finally {} return q; }
int k10(bool c, int x) { int q; if (c && x is int) { q = 1; } else { q = 2; } return q; }
int k11(int x) { late int q; x ?? (q = 1); return q; } // 3.9
int k12(int x) { void w() { int q; if (x is! int) {} else { q = 1; } q; } return 1; } // 3.8
int k13(Object o) { final b = o is List<Object?>; if (o is List<dynamic>) { if (b) { o.first.foo(); } } return 1; } // 3.8
int k14(Object o) { final b = o is List<dynamic>; if (o is List<Object?>) { if (b) { o.first.foo(); } } return 1; } // 3.9
void main() {}
