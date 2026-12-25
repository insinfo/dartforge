// JS117. `e as T` only tests the value of `e`: the type written is not the
// context of `e`, so nothing is inferred from it, and an object with a `call`
// method is not torn off to become a function.
class B {}

class C {
  B call(B b) => b;
}

class D {
  T call<T>(T x) => x;
}

typedef BToB = B Function(B);

T id<T>(T x) => x;

void t(String name, Object? Function() f) {
  try {
    final v = f();
    print('$name: ${v is Function ? 'a function' : v}');
  } on TypeError {
    print('$name: TypeError');
  }
}

int asInt<T>(T x) => (x as int) + 1;

Object? asT<T>(Object? x) => x as T;

class Box<T> {
  final T value;
  Box(Object? o) : value = o as T;
  T of(C c) => c as T;
}

/// The same tests in patterns.
Object? inPattern<T>(Object? x) {
  switch (x) {
    case var y as T:
      return y;
  }
}

Object? callableInPattern(C c) {
  switch (c) {
    case var f as BToB:
      return f;
  }
}

Object? declared((List<Object>, int) r) {
  var (a as List<int>, b) = r;
  return [a, b];
}

Future<Object?> awaited(Future<C> c) async => await c as BToB;

Future<void> main() async {
  final C c = C();
  final Object o = C();
  final dynamic d = C();
  t('class', () => c as BToB);
  t('Object', () => o as BToB);
  t('dynamic', () => d as BToB);
  t('nullable', () => c as BToB?);
  t('Function', () => c as Function);
  t('Object to Function', () => o as Function);
  t('generic call', () => D() as int Function(int));
  t('tear-off', () => c.call as BToB);
  t('implicit', () {
    BToB f = c;
    return identical(f, c);
  });
  t('generic function', () => id as int Function(int));
  t('generic closure', () {
    T f<T>(T x) => x;
    return f as int Function(int);
  });
  t('instantiated', () => (id<int>) as int Function(int));
  t('closure', () => ((x) => x) as int Function(int));
  t('list', () => [] as List<int>);
  t('list in parentheses', () => ([]) as List<int>);
  t('list with elements', () => [1] as List<Object>);
  t('conditional', () => (o == d ? [1] : []) as List<int>);
  t('map', () => {} as Map<int, int>);
  t('set', () => <int>{1} as Set<Object>);
  t('nested', () => [[]] as List<List<int>>);
  t('record', () => ([], 1) as (List<int>, int));
  t('call', () => id([]) as List<int>);
  t('call of dynamic', () => (d as dynamic) as Function);
  t('record with a function', () => (c, id) as (BToB, int Function(int)));
  t('named field', () => (a: [], b: 1) as ({List<int> a, int b}));
  t('type variable', () => asInt<Object>(1));
  t('to a type variable', () => asT<List<int>>([1]));
  t('to a type variable, list', () => asT<List<int>>([]));
  t('to a type variable, function', () => asT<BToB>(c));
  t('to a type variable, itself', () => identical(asT<C>(c), c));
  t('field', () => Box<BToB>(c).value);
  t('method', () => Box<BToB>(c.call).of(c));
  t('pattern', () => inPattern<int>(1));
  t('pattern, function', () => inPattern<BToB>(c));
  t('pattern, generic function', () => inPattern<int Function(int)>(id));
  t('pattern, static type', () => callableInPattern(c));
  t('declaration pattern', () => declared((<int>[1], 2)));
  t('declaration pattern, list', () => declared((<Object>[1], 2)));
  t('num to int', () {
    num n = 2;
    return n as int;
  });
  t('fraction to int', () => (1.5 as dynamic) as int);
  try {
    print(await awaited(Future.value(c)));
  } on TypeError {
    print('await: TypeError');
  }
}
