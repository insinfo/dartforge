// sdk-wrong: UP136, language specification, "Redirecting Factory Constructors" and "Type Aliases": the redirectee may be a type alias used as a class, and a type name may have an import prefix. The front end of 3.6.2 and 3.14.5 refuses every `p.Alias` here ("Couldn't find constructor"), while it accepts the class with the prefix and the alias without it. `dart analyze` finds no error.
import 'lib.dart' as p;

extension type Source(Object? data) {
  factory Source.unnamed(Object? x) = p.Alias;
  factory Source.make(Object? x) = p.Alias.make;
  factory Source.generic(Object? x) = p.Generic<int>.make;
}

class Base {
  Base();
  factory Base.unnamed() = p.ClassAlias;
  factory Base.named() = p.ClassAlias.named;
}

void main() {
  print(Source.unnamed(1).data);
  print(Source.make(2).data);
  print(Source.generic(3).data);
  print(Base.unnamed().runtimeType);
  final tear = Base.named;
  print(tear().runtimeType);
}
