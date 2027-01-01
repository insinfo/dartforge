// A generator converts the `dynamic` value of a `yield` to the element type, and that of a `yield*` to the return type: the error is thrown at the `yield`.
dynamic n;
dynamic s = 'a';
dynamic l = <Object?>[1, 'b'];
dynamic st = Stream<Object?>.fromIterable([1, 'b']);
Iterable<int> a() sync* {
  yield n;
}

Iterable<int> b() sync* {
  yield* n;
}

Iterable<int> c() sync* {
  yield* l;
}

Iterable<int> d() sync* {
  yield s;
}

Stream<int> e() async* {
  yield n;
}

Stream<int> f() async* {
  yield* st;
}

Stream<int> g() async* {
  yield s;
}

Iterable<T> h<T>() sync* {
  yield n;
}

Iterable i() sync* {
  yield n;
  yield* l;
}

Iterable<int> j() sync* {
  try {
    yield s;
  } catch (e) {
    print('in $e');
    yield 7;
  }
}

Stream<int> k() async* {
  try {
    yield s;
  } catch (e) {
    print('in $e');
    yield 7;
  }
}

Object? m() sync* {
  yield s;
  yield* l;
}

Iterable<double> o() sync* {
  dynamic x = 1;
  yield x;
}

Iterable<int> tryYield() sync* {
  try {
    yield n;
  } catch (e) {
    print('caught');
    yield 1;
  }
}

Iterable<int> tryYieldEach() sync* {
  try {
    yield* n;
  } catch (e) {
    print('caught');
    yield 1;
  }
}

void caught() {
  for (final f in [tryYield, tryYieldEach]) {
    try {
      print(f().toList());
    } catch (e) {
      print('out $e');
    }
  }
  try {
    final i = tryYield().iterator;
    print(i.moveNext());
  } catch (e) {
    print(e);
  }
}

class Q<T> {
  Iterable<T> p(dynamic x) sync* {
    yield x;
  }

  Stream<T> q(dynamic x) async* {
    yield x;
  }
}

Future<void> t(String name, dynamic Function() f) async {
  try {
    final v = f();
    print('$name ${v is Stream ? await v.toList() : v.toList()}');
  } catch (e) {
    print('$name $e ${e.runtimeType == TypeError || e is TypeError}');
  }
}

void main() async {
  await t('a', a);
  await t('b', b);
  await t('c', c);
  await t('d', d);
  await t('e', e);
  await t('f', f);
  await t('g', g);
  await t('h', () => h<int>());
  await t('h?', () => h<int?>());
  await t('i', i);
  await t('j', j);
  await t('k', k);
  await t('m', () => m());
  await t('o', o);
  await t('p', () => Q<int>().p('x'));
  await t('q', () => Q<int>().q('x'));
  await t('p0', () => Q<int>().p(null));
  Iterable<int> loc() sync* {
    yield s;
  }

  await t('loc', loc);
  final Iterable<int> Function() clo = () sync* {
    yield s;
  };
  await t('clo', clo);
  final clo2 = () sync* {
    yield s;
  };
  await t('clo2', clo2);
  caught();
}
