// An extension type that writes its primary constructor as `E.new`: the same constructor as the one of
// `extension type E(int v)`, called, redirected to, torn off, constant, in an annotation and through an alias.
extension type const E.new(int v) {
  factory E.r(int v) = E.new;
  factory E.q(int v) = E;
  const E.k(int v) : this(v);
  const E.next(int v) : this.new(v + 1);
  static const E one = E(1);
}

typedef A = E;

extension type Sub.new(int v) implements E {}

@E(3)
void main() {
  print(E(1).v);
  print(E.new(2).v);
  print(E.r(3).v);
  print(E.q(4).v);
  print(E.k(5).v);
  print(E.one.v);
  print(const E(6).v);
  print(const {identical(E.next(1), E(2)), false}.length);
  print(const [E(7), E.new(8), A(9), A.new(10)]);
  print([1, 2].map(E.new).toList());
  const E Function(int) f = E.new;
  print(f(11).v);
  print(identical(f, A.new));
  print(Sub(12).v);
  print(switch (13 as E) { E(:final v) => v });
}
