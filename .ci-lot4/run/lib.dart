class C {
  final int a;
  const C(this.a);
  const C.other(this.a);
  static const k = 4;
}
const c = C(0);
class G<T> {
  const G(T x);
  const G.named(T x);
}
extension type const X(int i) { const X.two() : i = 2; static const k = 1; }
enum En { a }
typedef TC = C;
