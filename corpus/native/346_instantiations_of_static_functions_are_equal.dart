// An instantiation of a static function (top-level, static or constructor) is
// equal to every other one with the same type arguments, whether it is written,
// chosen by the context or taken from a variable. A constant one is a constant:
// also through a constant variable. With type variables it is not.
class G<T> {
  final T v;
  G(this.v);
  G.n(this.v);
  factory G.f(T x) => G(x);
  static T s<T>(T x) => x;
  T m<S>(S x) => v;
}

class L<T> {
  L();
}

class A {
  A();
}

typedef B1<T extends num> = G<T>;
typedef B2<T extends num> = G<T>;
typedef U1<T> = A;

class F {
  final Object f;
  const F(this.f);
}

T top<T>(T x) => x;
const g = G.new;
const t = top;
const s = G.s;
const gd = G<int>.new;
const td = top<int>;

class K {
  static const g = G.new;
  static final h = G.new;
}

G<X> Function(X) gx<X>() => g;
X Function(X) tx<X>() => t;
X Function(X) te<X>() => t<X>;
X Function(X) tt<X>() => top;
bool eq(Object a, Object b) => a == b;
void constants() {
  final G<int> Function(int) a = g;
  final a2 = g<int>;
  print([identical(a, gd), identical(a2, gd), identical(a, a2)]);
  final int Function(int) b = t;
  final b2 = t<int>;
  print([identical(b, td), identical(b2, td), identical(b, b2)]);
  final int Function(int) c = s;
  print([identical(c, s<int>), identical(c, G.s<int>)]);
  final G<int> Function(int) k = K.g, h = K.h;
  print([identical(k, gd), identical(h, gd), eq(h, gd), h.hashCode == gd.hashCode]);
  print([
    identical(gx<int>(), gd),
    identical(tx<int>(), td),
    identical(te<int>(), td),
    identical(tt<int>(), td)
  ]);
  print([
    eq(gx<int>(), gd),
    eq(tx<int>(), td),
    eq(te<int>(), td),
    eq(tt<int>(), td),
    identical(tx<int>(), tx<int>()),
    identical(tt<int>(), tt<int>())
  ]);
  const l = G.new;
  final G<int> Function(int) li = l;
  print(identical(li, gd));
  final v = top;
  final int Function(int) vi = v, vj = v;
  print([
    identical(vi, vj),
    vi == vj,
    vi == td,
    vi.hashCode == td.hashCode,
    {vi, td, b}.length
  ]);
  final p = (G.new as dynamic) as G<T> Function<T>(T);
  print(eq(p<int>, gd));
  final o = G(1);
  final int Function(int) m = o.m, m2 = o.m;
  print([m == m2, identical(m, m2)]);
  L<X> Function<X>() ll = L.new;
  print(eq(ll<int>, L<int>.new));
}

G<X> Function(X) v_a<X>() => G<X>.new;
G<X> Function(X) v_b<X>() => G.new;
G<X> Function(X) v_c<X>() => G<X>.f;
X Function(X) v_d<X>() => G.s;
X Function(X) v_e<X>() => G.s<X>;
extension type E<T>(T v) {
  E.n(this.v);
  static T s<T>(T x) => x;
}
E<X> Function(X) v_f<X>() => E<X>.new;
E<X> Function(X) v_g<X>() => E.n;
void variables() {
  print([
    identical(v_a<int>(), G<int>.new),
    identical(v_a<int>(), v_a<int>()),
    v_a<int>() == G<int>.new
  ]);
  print([
    identical(v_b<int>(), G<int>.new),
    identical(v_b<int>(), v_b<int>()),
    v_b<int>() == G<int>.new
  ]);
  print(
      [identical(v_c<int>(), G<int>.f), identical(v_c<int>(), v_c<int>()), v_c<int>() == G<int>.f]);
  print(
      [identical(v_d<int>(), G.s<int>), identical(v_d<int>(), v_d<int>()), v_d<int>() == G.s<int>]);
  print(
      [identical(v_e<int>(), G.s<int>), identical(v_e<int>(), v_e<int>()), v_e<int>() == G.s<int>]);
  print([
    identical(v_f<int>(), E<int>.new),
    identical(v_f<int>(), v_f<int>()),
    v_f<int>() == E<int>.new
  ]);
  print(
      [identical(v_g<int>(), E<int>.n), identical(v_g<int>(), v_g<int>()), v_g<int>() == E<int>.n]);
  print([
    identical(E<int>.n, E<int>.n),
    identical(G<int>.f, G<int>.f),
    {v_a<int>(), v_b<int>(), G<int>.new}.length
  ]);
}

void aliases() {
  final B1f = B1.new, B1g = B1.new, u = U1.new;
  final G<int> Function(int) b1 = B1.new;
  print([eq(B1f<int>, B1g<int>), eq(B1f<int>, G<int>.new), eq(B1f<int>, b1)]);
  print([eq(u<int>, u<int>), eq(u<int>, u<String>), eq(u<int>, A.new)]);
  const cb = B1.new;
  final G<int> Function(int) cbi = cb;
  print([eq(cbi, B1f<int>), eq(cbi, G<int>.new), identical(cbi, cb<int>)]);
}

void others() {
  print([identical(const F(G.new), const F(g)), identical(const F(top<int>), const F(td))]);
  print(identical(const F(G<int>.new), const F(gd)));
  final set = <Object>{gx<int>(), G<int>.new, gx<num>(), G<num>.new, G<int>.n, tx<int>(), top<int>};
  print(set.length);
  print([eq(gx<int>(), gx<num>()), eq(G<int>.new, G<int>.n), eq(top<int>, G.s<int>)]);
}

void main() {
  constants();
  variables();
  aliases();
  others();
}
