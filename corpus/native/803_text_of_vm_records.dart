// Exercise positional and named shapes, sorted names, recursive VM field text,
// type objects and avoidance of a throwing toString in errors.
class P<T> {
  String toString() => throw 'unsafe';
}

Type typeOf<T>() => T;

void main() {
  for (final x in <Object>[
    (), (1,), (1, a: 2), (z: true, a: null), ('plain', b: 1.5, a: -2),
    (1, (b: 2, a: (3, 4))), (P<int>(), list: [1], map: const {1: 2}),
    ('ab', #symbol, RegExp('x'), {1}), (int, typeOf<(int, String)>()),
    (typeOf<void Function(int)>(),), (1, (2, (3, (4, (5,))))),
  ]) {
    print(Error.safeToString(x));
  }
  print((1, a: 2));
  print(ArgumentError.value((P<int>(), a: 2)));
}
