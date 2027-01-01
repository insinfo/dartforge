// @dart=3.14
extension type const E(int v) {}
extension type const G<T>(T v) {}
extension type N(int v) {}
extension type const P._(int v) {}
typedef A = E;
class C { final Object? f; const C([this.f = A.new]); const C.i() : f = A.new; const C.j() : f = const A(2); }
@A(1)
@E(1)
void g([Object? e = const A(1)]) => print(e);
void main() { g(); print((const C.j()).f); switch (1 as Object?) { case const A(1): print('one'); } print(const C() == const C.i()); }
