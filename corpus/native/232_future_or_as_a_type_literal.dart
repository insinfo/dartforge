// `FutureOr<T>` written as an expression is the union type, with its normal
// form, and not a class: `FutureOr<dynamic>` is `dynamic`.
import 'dart:async';
import 'dart:async' as prefixed;

typedef N<T> = T?;
typedef Alias<T> = FutureOr<T>;
typedef Fixed = FutureOr<Object>;

class Box<T> {
  Type get inside => FutureOr<T>;
  Type get nested => Box<FutureOr<T>>;
}

void show<B>() {
  print('$B ${FutureOr<B>} ${prefixed.FutureOr<B>} ${N<FutureOr<B>>}');
  print(FutureOr<B> == Alias<B>);
  print(Box<B>().inside == FutureOr<B>);
  print(Box<B>().nested);
}

void main() {
  show<dynamic>();
  show<void>();
  show<Object>();
  show<Object?>();
  show<Null>();
  show<Never>();
  show<int>();
  show<int?>();
  show<FutureOr<int>>();
  print([FutureOr, FutureOr<int>, FutureOr<dynamic>, FutureOr<Null>]);
  print([Alias, Alias<int>, Fixed, prefixed.FutureOr]);
  const constant = FutureOr<Object?>;
  print(constant == Object);
  print(constant);
  print({FutureOr<Object>: 1}[Object]);
  print([FutureOr<int>].contains(Alias<int>));
  print(Null == null.runtimeType);
}
