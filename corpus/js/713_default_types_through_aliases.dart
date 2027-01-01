// prod-list-class: 21: dart2js cannot be the reference, because it names type parameters as dartdevc does.
// ddc-wrong: dartdevc 3.6.2 names the type parameters of a generic function type T1, T2, ... in its text, where the VM writes Y0, Y1, ...; nothing else differs.
// The default types of a bound written with an alias: the parameter's variance in the alias
// chooses between the upper type and `Never`, and one that is neither covariant nor
// contravariant takes the upper type. A bound written as a function type goes by position.
typedef Inv<T> = T Function(T);
typedef Con<T> = void Function(T);
typedef Un<T> = List<int>;
typedef Pair<A, B> = A Function(B);
Object? a<X extends Inv<Y>, Y extends num>() => X;
Object? b<X extends Un<X>>() => X;
Object? c<X extends void Function<T extends Y>(T), Y extends num>() => X;
Object? d<X extends List<Inv<Y>>, Y extends num>() => X;
Object? e<X extends Inv<X>>() => X;
Object? f<X extends Con<X>>() => X;
Object? g<X extends Con<Y>, Y extends num>() => X;
Object? h<X extends T Function<T extends X>(T)>() => X;
Object? i<X extends X Function(X)>() => X;
Object? j<X extends void Function(Y), Y extends List<Y>>() => X;
Object? k<X extends void Function(void Function(X))>() => X;
Object? l<X extends Pair<Y, int>, Y extends num>() => X;
Object? m<X extends Pair<int, Y>, Y extends num>() => X;

class K<X extends Inv<Y>, Y extends num> {
  Object? n<W extends Y, Z extends Inv<W>>() => Z;
  static Object? o<Z extends Inv<W>, W extends num>() => Z;
}
class P<X extends Con<Y>, Y extends num> {}
extension type E<X extends Inv<Y>, Y extends num>(int i) {
  Object? p<Z extends Inv<W>, W extends num>() => Z;
}

void show(String name, Object? Function() f) {
  try {
    print('$name ${f()}');
  } on TypeError {
    print('$name TypeError');
  }
}

void main() {
  final List<(String, dynamic)> all = [
    ('a', a), ('b', b), ('c', c), ('d', d), ('e', e), ('f', f), ('g', g),
    ('h', h), ('i', i), ('j', j), ('k', k), ('l', l), ('m', m),
    ('n', K<Inv<int>, int>().n), ('o', K.o),
  ];
  for (final (name, x) in all) {
    show(name, () => x());
  }
  Object? local<X extends Inv<Y>, Y extends num>() => X;
  Object? against<X extends Con<Y>, Y extends num>() => X;
  dynamic x = local;
  show('local', () => x());
  x = against;
  show('against', () => x());
  x = <X extends Inv<Y>, Y extends num>() => X;
  show('closure', () => x());
  print(K);
  print(P);
  print(<K>[].runtimeType);
  print(K<Inv<num>, num>);
}
