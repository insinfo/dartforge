// A local generic constant that is only read with known type arguments needs no
// declaration of its own; the one that a closure, a `late` initializer or type
// arguments of the run time still read does.
typedef IntFn = int Function(int);
T id<T>(T value) => value;
T other<T>(T value) => value;

IntFn constant() {
  const onlyInstantiated = id;
  IntFn f = onlyInstantiated;
  return f;
}

IntFn different() {
  const onlyInstantiated = other;
  return onlyInstantiated;
}

T Function(T) runtime<T>() {
  const c = id;
  return c;
}

void main() {
  print(identical(constant(), constant()));
  print(identical(constant(), id<int>));
  print(identical(constant(), different()));
  print(runtime<int>()(42));
  print(runtime<String>()('ok'));
  print(identical(runtime<int>(), runtime<int>()));
  final f = id;
  IntFn a = f, b = f;
  print(identical(a, b));
  const keep = id;
  IntFn fixed = keep;
  print(identical(fixed, constant()));
  print((() => keep<String>('captured'))());
  const captured = id;
  print(identical((() => captured)(), id));
  late final IntFn lazy = (() {
    print(captured('init'));
    throw StateError('lazy');
  })();
  print('before');
  try {
    lazy(1);
  } on StateError {
    print('caught');
  }

  // In the blocks that have a scope of their own.
  for (final n in [1, 2, 3]) {
    const perTurn = other;
    IntFn g = perTurn;
    switch (n) {
      case 1:
        const inCase = id;
        IntFn h = inCase;
        print('${h(n)} ${identical(g, h)}');
      case 2:
        const inCase = other;
        print('${inCase<int>(n)} ${identical(g, inCase<int>)}');
      default:
        {
          const shadow = id;
          print(shadow<int>(n));
          {
            const shadow = other;
            IntFn inner = shadow;
            print(identical(inner, g));
          }
          print(identical(shadow, id));
        }
    }
  }
  const first = id, second = first;
  IntFn alias = second;
  print('${alias(7)} first second');
}
