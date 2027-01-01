// A factory that redirects to a type alias with another number of type
// parameters than its class: the written arguments are those of the alias. The
// CFE 3.6.2 and 3.14.5 refuse the program ("Expected 2 type arguments"), so it
// is not in the corpus.
class Box<T> {
  Box();
  factory Box.own() = Same<T>;
  factory Box.named() = Same<T>.named;
  factory Box.list() = InList<T>;
  factory Box.fixed() = OfNever<String>;
}

class Sub<T, E> extends Box<T> {
  Sub();
  Sub.named();
}

typedef Same<X> = Sub<X, void>;
typedef InList<X> = Sub<X, List<X>>;
typedef OfNever<X> = Sub<Never, X>;

void main() {
  print(Box<int>.own().runtimeType);
  print(Box<String>.named().runtimeType);
  print(Box<int>.list().runtimeType);
  print(Box<int>.fixed().runtimeType);
  print(Box<int>.list() is Sub<num, Iterable<Object>>);
  print(Box<int>.list() is Sub<int, List<String>>);
}
