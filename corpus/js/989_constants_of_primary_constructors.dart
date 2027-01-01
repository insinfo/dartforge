// Constants made with the primary constructor of an extension type: created through an alias, and torn off
// from the type, from an alias and from an instantiated type, which the front end and the analyzer accept.
extension type const E(int v) {
  static const a = E.new;
}
extension type const N.n(int v) {}
extension type const G<T>(T v) {}
extension type P(int v) {}
typedef A = E;
typedef AN = N;
typedef AG<X> = G<List<X>>;
typedef AR<X> = G<X>;
typedef AP = P;
const t1 = E.new;
const t2 = N.n;
const t3 = G.new;
const t4 = G<int>.new;
const t5 = A.new;
const t6 = AN.n;
const t7 = AG.new;
const t8 = AG<int>.new;
const t9 = AR.new;
const t10 = P.new;
const t11 = AP.new;
const c1 = A(1);
const c2 = AN.n(1);
const c3 = AG<int>([1]);
const c4 = AG([1]);
const c5 = AR<int>(1);
const l = [E.new, A.new];
const m = {E(1): 1, A(2): 2};
@A(1)
void f([A x = const A(1), Object? g = E.new]) {}
void main() {
  print([
    t1(1),
    t2(1),
    t3<int>(1),
    t4(1),
    t5(1),
    t6(1),
    t7<int>([1]),
    t8([1]),
    t9<int>(1),
    t10(1),
    t11(1)
  ]);
  print([c1, c2, c3, c4, c5, m]);
  print(identical(t1, t5));
  switch (1 as E) {
    case A(v: 1):
      print('one');
  }
  switch (1) {
    case const A(1):
      print('const');
  }
}
