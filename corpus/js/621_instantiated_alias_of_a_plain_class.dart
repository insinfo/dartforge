// sdk-wrong: UP54, feature specification of constructor tear-offs, "Tearing off constructors from type aliases": instantiated by the context, the alias gives the tear-off of the class
// sdk-3.14: vm-right
//
// A class without type parameters torn off through a generic type alias. With
// the type arguments, written or taken from the context, the alias is the
// class: the two tear-offs are the same function.
class A {
  A();
  A.named();
  factory A.made() => A();
}

typedef Ignores<T> = A;
typedef Bounded<T extends num> = A;
typedef OfAlias<T, S> = Ignores<S>;

const A Function() constant = Ignores.new;
const A Function() constantNamed = Bounded.named;
const Object direct = A.new;

bool same(A Function() a, A Function() b) =>
    a == b && identical(a, b) && a.hashCode == b.hashCode;

void main() {
  // The context instantiates the alias.
  final A Function() implicit = Ignores.new;
  final A Function() bounded = Bounded.new;
  final A Function() named = OfAlias.named;
  final A Function() made = Ignores.made;
  print([same(implicit, A.new), same(bounded, A.new), same(named, A.named)]);
  print([same(made, A.made), same(implicit, bounded), same(implicit, named)]);
  print([same(Ignores.new, OfAlias.new), same(Ignores.named, A.new)]);

  // The program writes the type arguments.
  print([same(Ignores<int>.new, implicit), same(OfAlias<int, int>.new, A.new)]);

  // Constants.
  print([identical(constant, direct), identical(constantNamed, A.named)]);
  print([identical(constant, implicit), constant == constantNamed]);
  print({implicit, bounded, constant, A.new, Ignores<String>.new}.length);

  // Without type arguments the alias has a generic function of its own.
  final Object generic = Ignores.new;
  print([generic == A.new, generic == Ignores.new, generic is A Function()]);

  print([implicit(), named(), made()].every((a) => a.runtimeType == A));
}
