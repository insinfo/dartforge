// A redirecting factory whose target is the primary constructor of an extension type
// that nothing else names.
extension type W(int n) {
  factory W.make(int n) = P.wrap;
  factory W.alias(int n) = Q.wrap;
  factory W.plain(int n) = R;
  const factory W.constant(int n) = T.wrap;
}

extension type P.wrap(int n) implements W {
  P.two() : this.wrap(2);
}

extension type Named.wrap(int n) implements W {
  Named.two() : this.wrap(2);
}

typedef Q = Named;

extension type R(int n) implements W {
  R.two() : this(2);
}

extension type const T.wrap(int n) implements W {
  const T.two() : this.wrap(2);
}

extension type Box<E>(E value) {
  factory Box.of(E value) = Kept<E>.keep;
}

extension type Kept<E>.keep(E value) implements Box<E> {
  Kept.twice(E a, E b) : this.keep(b);
}

extension type S.only(int n) {}

extension type V(int n) {
  factory V.make(int n) = S2.only;
}

extension type S2.only(int n) implements V {}

void main() {
  print(W.make(1).n);
  print(W.alias(2).n);
  print(W.plain(3).n);
  print(const W.constant(4).n);
  print(Box.of('five').value);
  print(V.make(6).n);
  final make = W.make;
  print([7, 8].map(make).toList());
}
