// vm-wrong: the VM keeps the second `?` of a nullable FutureOr whose argument is a nullable FutureOr
// NORM(`FutureOr<S>?`) is `FutureOr<S>` when `S` is nullable, whatever `S` is.
import 'dart:async';

typedef N<T> = T?;

Type typeOf<T>() => T;

class Box<T> {}

/// Prints [x] without the names of the classes, which dart2js shortens.
void show(Object? x) =>
    print('$x'.replaceAll(RegExp(r'minified:\w+|\bBox\b|\bFuture\b'), 'C'));

/// The union type written as an expression, with a type variable, next to the
/// same type as a type argument.
void literal<B>() {
  show('$B ${FutureOr<B>} ${typeOf<FutureOr<B>>()}');
  show('${typeOf<N<FutureOr<B>?>>()} ${typeOf<N<FutureOr<N<B>>>>()}');
  show(typeOf<N<FutureOr<B>?>>() == typeOf<FutureOr<B>?>());
  show(Box<N<FutureOr<B>?>>().runtimeType);
}

void main() {
  show(typeOf<N<FutureOr<FutureOr<int>?>>>());
  show(typeOf<N<FutureOr<FutureOr<int>?>>>() ==
      typeOf<FutureOr<FutureOr<int>?>>());
  show(typeOf<N<FutureOr<int?>>>());
  show(typeOf<N<FutureOr<int>>>());
  show(typeOf<N<FutureOr<FutureOr<int?>>>>());
  show(Box<N<FutureOr<FutureOr<String>?>>>().runtimeType);
  show(FutureOr<FutureOr<int>?>);
  literal<dynamic>();
  literal<Object>();
  literal<Null>();
  literal<Never>();
  literal<String>();
  literal<String?>();
  literal<FutureOr<String>>();
  literal<FutureOr<String>?>();
  literal<FutureOr<String?>>();
}
