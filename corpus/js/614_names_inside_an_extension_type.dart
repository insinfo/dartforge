// prod-follows-dart2js: the class of a list is `JSArray` in its text.
// What an unqualified name denotes inside an extension type: a local, a
// parameter, the representation field, a member, a library declaration.
int x = 100; String name = 'top'; int f() => 1; int get g => 7; set w(int v) => print('top w $v');
extension Ex on int { int get x => 5; }
extension type A(int x) { int get dbl => x * 2; int loc(int x) => x; int cl() => [1].map((x) => x).first + x; int str() => '$x'.length; static int st() => x0; static int x0 = 3; }
extension type B(int x) implements A { int own() => x + dbl; }
extension type C(int name) { String s() => '$name'; String s2() { var name = 'l'; return name; } String s3() => (() => '$name')(); int get f => 9; int h() => f; int k() => g; }
extension type D._(List<int> x) { D(int n) : this._([n]); D.two() : x = [2, 2]; int call(int y) => x.first + y; int c() => this(1); void put(int v) { x[0] = v; x[0] += 1; x[0]++; } }
extension type W(int w0) { set w(int v) => print('W w $v'); void t() { w = 3; } }
extension type G<T>(T x) { T get v => x; List<T> l() => [x]; bool same(T y) => x == y; G<T> self() => G(x); }
class K { int x = 55; void t(A a) { print(x); print(a.x); } }
mixin M { int get x => 77; int m() => x; }
class MM with M {}
void main() {
  print(A(3).dbl); print(A(3).loc(8)); print(A(3).cl()); print(A(12).str()); print(A.st()); print(B(4).own()); print(B(4).x);
  print(C(6).s()); print(C(6).s2()); print(C(6).s3()); print(C(6).h()); print(C(6).k());
  final d = D(5); print(d(2)); print(d.c()); d.put(10); print(d.x); print(D.two().x);
  W(1).t(); w = 4;
  print(G<num>(1).l().runtimeType); print(G('a').same('a')); print(G<Object>(1).self().l().runtimeType);
  K().t(A(2)); print(MM().m()); print(x); print(3.x); print(name); print(f());
}
