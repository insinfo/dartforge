T top<T>(T x) => x;
T _hidden<T>(T x) => x;
const hidden = _hidden;
class C {
  static T st<T>(T x) => x;
  static const kept = st;
}
extension E on int {
  static T st<T>(T x) => x;
}
mixin M {
  static T st<T>(T x) => x;
}
enum N {
  a, b;
  static T st<T>(T x) => x;
}
extension type X(int i) {
  static T st<T>(T x) => x;
}
class D {
  const D(this.a);
  const D.named(this.a);
  factory D.make(int a) => D(a);
  final int a;
}
class G<T> {
  const G(this.a);
  final T a;
}
typedef A = C;
typedef GA<T> = G<T>;
