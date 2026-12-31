// The `dynamic` value that a local `async` function returns is converted to the value type of the written `Future`.
dynamic s = 'a';
dynamic n;
Future<void> t(String name, Future Function() f) async {
  try {
    final v = await f();
    print('$name $v');
  } catch (e) {
    print('$name $e');
  }
}

typedef Alias<T> = Future<T>;

class C<T> {
  Future<void> go(dynamic x) async {
    Future<T> h() async {
      return x;
    }

    await t('gen', h);
    Future<List<T>> h2() async => x;
    await t('gen2', h2);
  }
}

void main() async {
  Future<int> a() async {
    return s;
  }

  Future<int> b() async => s;
  Future<int> c() async {
    return n;
  }

  Future<int> d() async => n;
  Future<int?> e() async => n;
  Future<int> f() async {
    dynamic v = Future<Object?>.value('z');
    return v;
  }

  Future<int> g() async {
    dynamic v = Future<int>.value(5);
    return v;
  }

  Future<int> h() async {
    try {
      return s;
    } catch (e) {
      print('in');
      return 3;
    }
  }

  await t('a', a);
  await t('b', b);
  await t('c', c);
  await t('d', d);
  await t('e', e);
  await t('f', f);
  await t('g', g);
  await t('h', h);
  await C<int>().go('x');
  await C<int>().go(null);
  final Future<int> Function() k = () async => s;
  await t('k', k);
  final Future<int> Function() l = () async {
    return n;
  };
  await t('l', l);
  Future<int>? m() async => s;
  await t('m', () async => await m());
  Alias<int> o() async {
    return s;
  }

  await t('o', o);
}
