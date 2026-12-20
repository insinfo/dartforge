// Every way to create an extension type: with a keyword, through a `typedef`,
// with written type arguments, by the primary constructor and by others.
extension type const X(int i) {
  X.two(this.i);
  factory X.made() => X(9);
  static int count() => 3;
}

extension type const G<T>(T t) {
  G.two(this.t);
  factory G.listed(List<T> l) => G(l.first);
  Type get argument => T;
}

class K<T> {
  final T v;
  const K(this.v);
  const K.named(this.v);
  Type get argument => T;
}

typedef TX = X;
typedef TI = G<int>;
typedef TG<T> = G<T>;
typedef TL<T> = G<List<T>>;
typedef AK = K<int>;
typedef BK<T> = K<List<T>>;

void main() {
  print([new X(1), const X(2), new X.two(3), new X.made()]);
  print([new G<int>(4), const G(5), new G<String>.two('a'), new G.two('b').t]);
  const a = TX(1);
  final b = TX(2);
  print([a, b.i, TX.two(3), TX.made(), TX.count()]);
  print([new TX(4), const TX(5), new TX.two(6), new TX.made()]);
  print([TI(7), TI.two(8), new TI(9), const TI(10), new TI.two(11)]);
  print([TG(1), TG<String>('s'), TG<int>.two(2), TL<int>([3]).t.first]);
  print([TL<int>.two([4]).argument, new TL<int>([5]).argument]);
  print([TG<num>.listed([1, 2]).argument, TI.listed([7]).argument]);
  final make = TX.new, named = TX.two, generic = TG<int>.new, other = TI.two;
  print([make(1), named(2), generic(3), other(4)]);
  print([new AK(1).argument, new AK.named(2).argument, const AK.named(3).v]);
  print([new BK<int>([1]).argument, new BK<int>.named([2]).argument]);
}
