// sdk-wrong: UP55, feature specification of constructor tear-offs, "Tearing off constructors from type aliases": the context instantiates the alias of an extension type
//
// The constructors of an extension type torn off through a generic type alias
// that the context instantiates.
extension type E(int i) {
  E.zero() : i = 0;
}

extension type G<T>(T value) {
  factory G.made(T value) => G(value);
}

typedef Ignores<T> = E;
typedef Same<T> = G<T>;
typedef Lists<T> = G<List<T>>;

const E Function(int) constant = Ignores.new;

void main() {
  // The context instantiates the alias.
  final E Function(int) ignores = Ignores.new;
  final E Function() zero = Ignores.zero;
  final G<int> Function(int) same = Same.new;
  final G<int> Function(int) made = Same.made;
  final G<List<int>> Function(List<int>) lists = Lists.new;
  print([ignores(3), zero(), same(4), made(5), lists([6])]);
  print([ignores == E.new, zero == E.zero, constant == E.new]);
  print([same == G<int>.new, made == G<int>.made, lists == G<List<int>>.new]);
  print([same == G<num>.new, ignores == zero, same == made]);

  // The program writes the type arguments.
  print([ignores == Ignores<int>.new, same == Same<int>.new]);
  print([lists == Lists<int>.new]);
}
