class C {
  final Object n;
  const C(this.n);
  const C.k(int v) : n = v * 10;
  const C.named({this.n = 7});
  const C.optional([this.n = 8]);
}

mixin M {}
class E = C with M;
class Same = C with M;
class Deep = E with M;

class G<T> {
  final T t;
  const G(this.t);
  const G.k(this.t);
}

class H<T> = G<T> with M;
typedef HI = H<int>;

class D {
  final E e;
  const D(this.e);
  const D.l() : e = const E(1);
}
