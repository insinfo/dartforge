// A constant record is canonical by value, like a constant list or object:
// `const (C.k(1), 1)` and `const (C(10), 1)` are the same object, and so are
// equal record constants written with named fields in another order, nested
// in other records or collections, as default values, in another library and
// in a deferred part.
import 'other.dart' as o;
import 'later.dart' deferred as later;

class C {
  final int n;
  const C(this.n);
  const C.k(int v) : n = v * 10;
  @override
  String toString() => 'C($n)';
}

class G<T> {
  final T t;
  const G(this.t);
}

enum Color { red, green }

const top = (C.k(1), 1);
const named = (a: C(1), b: 'x');
const nested = ((1, C.k(2)), (x: (C(3),)));
const list = [(1, C.k(1)), (a: 2, b: C(2))];
const map = {(1, 2): (C.k(3), 3)};
const set = {(1, C(10)), (1, C.k(2))};

int f(int x) => x;

Object byDefault([Object r = const (C.k(1), 1)]) => r;
Object byName({Object r = const (b: 'x', a: C(1))}) => r;

bool same(Object? a, Object? b) => identical(a, b);

void main() async {
  // Objects as fields.
  print(identical(const (C.k(1), 1), const (C(10), 1)));
  print(identical(top, const (C(10), 1)));
  print(same(const (C.k(1), 2), const (C(10), 1)));
  // Folded fields and named fields in another order.
  print(identical(const (1 + 1, 2), const (2, 2)));
  print(identical(const (a: 1, b: 2), const (b: 2, a: 1)));
  print(identical(named, const (b: 'x', a: C.k(0))));
  print(identical(const (a: C.k(1), b: 'x'), const (b: 'x', a: C(10))));
  print(identical(const ('a' 'b', true), const ('ab', !false)));
  // Nested records.
  print(identical(nested, const ((1, C(20)), (x: (C(3),)))));
  print(identical(nested.$1, const (1, C(20))));
  print(identical(nested.$2.x, const (C(3),)));
  // Inside constant collections.
  print(identical(list[0], const (1, C(10))));
  print(identical(list[1], const (b: C.k(0), a: 2)));
  print(identical(list, const [(1, C(10)), (b: C(2), a: 2)]));
  print(identical(map.keys.first, const (1, 2)));
  print(identical(map[const (1, 2)], const (C(30), 3)));
  print(identical(map, const {(1, 2): (C(30), 3)}));
  print(set.length);
  // Other field kinds: type arguments, enums, types, tear-offs, null.
  print(identical(const (G<int>(1), 1), const (G<int>(1), 1)));
  print(identical(const (G<int>(1), 1), const (G<num>(1), 1)));
  print(identical(const (Color.red, int), const (Color.red, int)));
  print(identical(const (f, null), const (f, null)));
  print(identical(const ([1], {2: 3}), const ([1], {2: 3})));
  // Different values stay different.
  print(identical(const (1, 2), const (2, 1)));
  print(identical(const (a: 1), const (b: 1)));
  print(identical(const (1,), const (a: 1)));
  print(identical(const (C(1), 1), const (C(2), 1)));
  // Default values.
  print(identical(byDefault(), top));
  print(identical(byName(), named));
  // Another library.
  print(identical(o.top, top));
  print(identical(o.named(), named));
  print(identical(o.nested, nested));
  print(identical(o.inList[0], const (1, C(10))));
  // A deferred part.
  await later.loadLibrary();
  print(identical(later.top(), top));
  print(identical(later.named(), named));
  print(identical(later.nested(), nested));
  print(identical(later.inMap()[const (1, 2)], const (C(30), 3)));
  print([top, named, nested]);
}
