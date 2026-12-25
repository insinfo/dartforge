// sdk-wrong: UP30, language specification, "Redirecting Factory Constructors" and "Type Aliases": a factory that redirects to a type alias creates the type the alias stands for, so `= Alias` with `typedef Alias = N<double>` creates a `N<double>`, as `Alias()` does. The front end of 3.6.2 and 3.14.5 only takes the class from the alias and hands it the written arguments in their order (UP31 is the same cause).
class N<T extends num> implements Base {
  const N();
  const N.named();
}

class Pair<X, Y> implements Base {
  const Pair();
}

class Holder<T> implements Base {
  final Object value;
  const Holder(this.value);
}

typedef Doubles = N<double>;
typedef Renamed = Doubles;
typedef Swap<X, Y> = Pair<Y, X>;
typedef Lists<X> = Holder<List<X>>;
typedef Fixed<X, Y> = Pair<X, int>;

abstract class Base {
  const factory Base() = Doubles;
  const factory Base.named() = Doubles.named;
  const factory Base.renamed() = Renamed;
  factory Base.swap() = Swap<int, String>;
  factory Base.swapRaw() = Swap;
  factory Base.lists(int x) = Lists<int>;
  factory Base.listsRaw(int x) = Lists;
  factory Base.fixed() = Fixed<String, bool>;
  factory Base.again() = Middle.toAlias;
}

abstract class Middle implements Base {
  factory Middle.toAlias() = Both;
}

class Two<A> implements Middle {}

typedef Both = Two<Doubles>;

void main() {
  print(Base().runtimeType);
  print(Base.named().runtimeType);
  print(Base.renamed().runtimeType);
  print(Base.swap().runtimeType);
  print(Base.swapRaw().runtimeType);
  print(Base.lists(1).runtimeType);
  print(Base.listsRaw(1).runtimeType);
  print(Base.fixed().runtimeType);
  print(Base.again().runtimeType);
  print(identical(const Base(), const N<double>()));
  print(identical(const Base.renamed(), const Doubles()));
  print(Base() is N<double>);
  print(Base() is N<int>);
  print([Base.new, Base.swap].map((f) => f().runtimeType).toList());
}
