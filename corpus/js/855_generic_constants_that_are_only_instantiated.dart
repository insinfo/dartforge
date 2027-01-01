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

// Blocks inside closures inside blocks, with `late`, `switch`, `yield` and `await`:
// each text loses only its own declarations.
int twice(int Function(int) f, int n) => f(f(n));

int nested(int n) {
  const dropped0 = id;
  const kept0 = id;
  IntFn a = dropped0;
  late final int later = twice((x) {
    const dropped1 = id;
    IntFn b = dropped1;
    {
      const dropped2 = id;
      const kept2 = id;
      IntFn c = dropped2;
      switch (x) {
        case 1:
          const dropped3 = id;
          IntFn d = dropped3;
          final inner = () {
            const dropped4 = id;
            IntFn e = dropped4;
            {
              const kept4 = id;
              return [kept4, e(d(x))];
            }
          };
          return (inner()[1] as int) + 1;
        default:
          const dropped5 = id;
          IntFn d = dropped5;
          return identical(kept2, id) ? d(c(b(x))) + 10 : -1;
      }
    }
  }, n);
  const dropped6 = id;
  IntFn last = dropped6;
  return last(a(later)) + (identical((() => kept0)(), id) ? 100 : 0);
}

Iterable<int> generated(int n) sync* {
  for (int i = 0; i < n; i++) {
    const dropped7 = id;
    const kept7 = id;
    IntFn f = dropped7;
    yield f(i);
    late final IntFn g = (() {
      const dropped8 = id;
      IntFn h = dropped8;
      return identical(kept7, id) ? h : other<int>;
    })();
    yield g(i * 10);
  }
}

Future<int> awaited(int n) async {
  const dropped9 = id;
  const kept9 = id;
  IntFn f = dropped9;
  switch (await Future.value(n)) {
    case 1:
      const dropped10 = id;
      IntFn g = dropped10;
      return g(f(await Future.value(n)));
    default:
      return (() => kept9(n))() + 1;
  }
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
  print('${nested(1)} ${nested(5)} ${generated(3).toList()}');
  awaited(1).then(print);
  awaited(2).then(print);
}
