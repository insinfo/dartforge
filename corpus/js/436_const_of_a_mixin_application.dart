// The forwarded constructors of a mixin application are constant when the
// superclass's are and no mixin declares an instance field: `E.k(1)` without
// `const` in a constant context.
class C {
  final int n;
  const C(this.n);
  const C.k(int v) : n = v * 10;
  const C.named({this.n = 7});
  const C.optional([this.n = 8]);
}
mixin M {
  int get twice => n2 * 2;
  int get n2 => 1;
}
mixin S {
  static int count = 0;
}
class E = C with M;
class F = E with S;
class G<T> {
  final T t;
  const G(this.t);
}
class H<T> = G<T> with S;
class W {
  final E e;
  const W([this.e = const E(3)]);
}
typedef A = E;
const top = [E.k(4), F(5), F.named()];
void main() {
  const a = E.k(1);
  const b = E(2);
  const c = <E>{E.named(n: 1), E.new(2), A.k(1)};
  const h = H(1);
  const H<num> hn = H(1);
  const w = W(E.k(9));
  print('${a.n} ${b.n} ${identical(a, const E.k(1))} ${identical(a, c.last)}');
  print('${c.length} ${c.first.n} ${top.map((e) => e.n).toList()} ${top[1].runtimeType}');
  print('${h.runtimeType} ${hn.runtimeType} ${identical(h, const H<int>(1))} ${w.e.n}');
  print(a.twice);
  const optional = [E.optional(), E.optional(9), E.named()];
  print(optional.map((e) => e.n).toList());
  switch (a as Object) {
    case const E.k(2):
      print('two');
    case const (E.k(1)):
      print('one');
  }
}
