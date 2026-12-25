// An extension type that implements a class is not one more class for the calls of its
// members: the object is of the representation class, also through `dynamic`.
class A { int f() => 1; int get g => 10; int h = 100; }
class C extends A { int f() => 3; int get g => 30; }
extension type E(A a) implements A { int f() => 2 + a.h; int get g => 20; }
extension type F(A a) implements A {}
abstract interface class I { String s(); }
class J implements I { String s() => 'J'; }
extension type K(J j) implements J { String s() => 'K${j.s()}'; }
@pragma('vm:never-inline') int call(A a) => a.f() + a.g + a.h;
@pragma('vm:never-inline') String text(I i) => i.s();
@pragma('vm:never-inline') bool isA(Object o) => o is A;
void main(List<String> x) {
  final l = <A>[A(), C(), E(A()), E(C()), F(C())];
  for (final a in l) { print('${call(a)} ${a.f()} ${isA(a)} ${a.runtimeType}'); }
  print(E(C()).f()); print(E(C()).g); print(text(K(J()))); print(K(J()).s());
  dynamic d = E(A()); print(d.f()); print(d.g);
}
