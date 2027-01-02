// @dart=2.14
T id<T>(T x) => x;
class A { T m<T>(T x) => x; }
class B extends A { T m<T>(T x) => x; int Function(int) get a => super.m; int Function(int) get b => this.m; int Function(int) get c => m; }
void main() { print(B().a(1)); print(B().b(1)); print(B().c(1)); }
