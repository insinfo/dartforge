// The default types of a class or alias used as a value, through the aliases of its bounds:
// `Never` in a contravariant position (FE55).
typedef Sink<T> = void Function(T);
typedef Source<T> = T Function();
typedef Nested<T> = Sink<Sink<T>>;
typedef Both<T> = T Function(T);
typedef WithName<T> = void Function({required T v});
typedef WithOptional<T> = void Function([T]);
typedef NullableSink<T> = void Function(T?);

class C<X extends Sink<X>> {
  const C();
}

class D<X extends Source<X>> {
  const D();
}

class E<X extends Sink<num>> {
  const E();
}

class Mutual<X extends Sink<Y>, Y extends Source<X>> {}

class Twice<X extends Nested<X>> {}

class RawBound<X extends Bounded> {}

class Named<X extends WithName<X>> {}

class Optional<X extends WithOptional<X>> {}

class Nullable<X extends NullableSink<X>> {}

class Dep<X extends Sink<Y>, Y> {}

typedef Bounded<T extends num> = Sink<T>;

class Mixed<X extends Both<Y>, Y extends num> {}

class Box<T> {}

typedef Consumer<X extends Box<X>> = Sink<X>;

Type typeOf<T>() => T;

void main() {
  print(C);
  print(typeOf<D>());
  print(E);
  print(E().runtimeType);
  print(new E().runtimeType);
  print((const E()).runtimeType);
  const types = [C, D];
  print(types[0]);
  print(types[1]);
  print(Mutual);
  print(Twice);
  print(RawBound);
  print(Mixed);
  print(Consumer);
  C<Sink<Object?>> c = C();
  D<Source<Never>> d = const D();
  print(c.runtimeType);
  print(d.runtimeType);
  print(Named);
  print(Optional);
  print(Nullable);
  print(Dep);
}
