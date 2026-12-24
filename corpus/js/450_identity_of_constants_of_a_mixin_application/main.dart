// Identity of the constants that a mixin application creates through the
// constructors it forwards: that of the class, the type arguments and the
// fields, whatever the constructor or the library that writes the creation.
import 'other.dart' as o;
import 'shapes.dart';

const l1 = [E(1)];
const first = E.k(1);

Object same() => const [E(1)];
void f([E e = const E.k(1)]) => print('default ${identical(e, first)}');

String which(Object? x) => switch (x) {
      const E.k(1) => 'E.k(1)',
      const (E.named()) => 'E.named()',
      const H<int>.k(1) => 'H<int>(1)',
      const (H<num>(1)) => 'H<num>(1)',
      const [E(1)] => 'list',
      const Same(1) => 'Same(1)',
      _ => 'other',
    };

String old(Object? x) {
  switch (x) {
    case const Same.k(1):
      return 'Same(10)';
    case const E.optional():
      return 'E.optional()';
    default:
      return 'other';
  }
}

void typeArguments() {
  const h1 = H<int>(1), h2 = H(1), h3 = H<num>(1), h4 = H<int>.k(1);
  const h5 = HI(1), h6 = HI.k(1);
  const H<num> h7 = H(1);
  print([identical(h1, h2), identical(h1, h3), identical(h1, h4)]);
  print([identical(h1, h5), identical(h1, h6), identical(h7, h3)]);
  print([identical(h7, h1), identical(h7, o.inferred), h3.runtimeType]);
  print(identical(const H<int>.k(1), const H<num>.k(1)));
  print(identical(const H<Object>(1), const H<Object?>(1)));
  print(identical(const H<List<int>>([1]), const H<List<int>>.k([1])));
  print(identical(const H<List<int>>([1]), const H<List<num>>([1])));
}

void constructors() {
  const e1 = E.k(1), e2 = E(10), e3 = E.new(10);
  print([identical(e1, e2), identical(e2, e3), identical(e1, C.k(1))]);
  const n1 = E.named(), n2 = E.named(n: 7), n3 = E(7), n4 = E.named(n: 8);
  print([identical(n1, n2), identical(n1, n3), identical(n1, n4)]);
  const o1 = E.optional(), o2 = E.optional(8), o3 = E.optional(9);
  print([identical(o1, o2), identical(o1, n4), identical(o1, o3)]);
  // The same shape in other classes is another constant.
  const same = Same.k(1), base = C.k(1);
  print([identical(e1, same), identical(e1, base)]);
  print([identical(same, const Same(10)), identical(base, const C(10))]);
  print([same.runtimeType, base.runtimeType]);
}

void collections() {
  print([identical(l1, same()), identical(l1, const [Same(1)])]);
  print(identical(const [E.k(1)], const [E(10)]));
  print(identical(const {E(1): 'x'}, const {E(1): 'x'}));
  print(const {E(1): 'x', E.k(1): 'y'}[const E(10)]);
  const set = {E(1), E.k(1), Same(1)};
  print([set.length, set.contains(const E(10)), set.contains(E(10))]);
  print(identical(set, const {E(1), E.k(1), Same(1)}));
  const d = D(E(1)), dl = D.l();
  print(identical(d, dl));
  const nested = E(E(E.k(2)));
  print(identical(nested, const E(E(E(20)))));
  print(identical((nested.n as E).n, const E(20)));
}

void libraries() {
  print([identical(o.fromOther, const E.k(1)), identical(o.unnamed(), first)]);
  print(identical(o.list, const [E(1), H<int>(2)]));
  print(identical(o.list, const [E(1), H<num>(2)]));
  print(identical(o.map, const {E(1): H<num>(2)}));
  print(identical(o.closure(), const H<int>(3)));
}

void main() {
  typeArguments();
  constructors();
  collections();
  libraries();
  f();
  for (final x in [E(10), const E(10), const E(7), const H<int>(1)]) {
    print([which(x), old(x)]);
  }
  for (final x in [const H<num>(1), same(), const Same(1), const Same(10)]) {
    print([which(x), old(x)]);
  }
  print([which(const E(8)), old(const E(8)), old(const E.optional(9))]);
}
