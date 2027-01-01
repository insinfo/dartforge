// sdk-wrong: UP30, language specification, "Type Aliases" (an alias used as a class: an instance creation and the redirectee of a factory are in the same list) and "Redirecting Factory Constructors": a raw `Alias.make` with `typedef Alias<X> = Target<X, List<X>>` infers `X` and stands for `Target<X, List<X>>`, as the call `Alias.make()` of `Source.call` does in every official tool. The specification does not write the inference of a redirection, so the call is the reference. The front end of 3.6.2 and 3.14.5 infers the parameters of the class instead, and `B` becomes `dynamic`. `dart analyze` infers nothing here: it reads `Alias` as `Alias<dynamic>` and reports redirect_to_invalid_return_type on each raw redirect.
typedef Alias<X> = Target<X, List<X>>;
typedef Renamed<Z> = Alias<Z>;

class Source<T> {
  Source();
  factory Source.redirect() = Alias.make;
  factory Source.renamed() = Renamed.make;
  factory Source.unnamed() = Alias;
  factory Source.call() {
    return Alias.make();
  }
}

class Target<A, B> implements Source<A> {
  Target();
  Target.make();
}

// The two arguments come from the context, in the order of the class.
abstract class Both<A, B> {
  factory Both() = Crossed.make;
}

typedef Crossed<X, Y> = Pair<Y, X>;

class Pair<A, B> implements Both<A, B> {
  Pair.make();
}

extension type View<T>(Object? data) {
  factory View.inferred(T x) = ViewAlias.make;
}

typedef ViewAlias<X> = Shown<X, List<X>>;

extension type Shown<T, U>(Object? data) implements View<T> {
  factory Shown.make(Object? x, {String tag = 'default'}) {
    print('$T/$U/$tag');
    return Shown(x);
  }
}

void main() {
  print(Source<double>.call().runtimeType);
  print(Source<double>.redirect().runtimeType);
  print(Source<String>.renamed().runtimeType);
  print(Source<int>.unnamed().runtimeType);
  final tear = Source<bool>.redirect;
  print(tear().runtimeType);
  print(Both<int, String>().runtimeType);
  View<double>.inferred(0);
}
