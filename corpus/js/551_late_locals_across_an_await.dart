// `late` locals of `async` functions and generators, read and written around an `await`.
T log<T>(String s, T v) {
  print(s);
  return v;
}

Future<T> al<T>(String s, T v) async {
  print(s);
  return v;
}

Future<void> t(String name, Future<Object?> Function() f) async {
  try {
    print('$name: ${await f()}');
  } catch (e) {
    print('$name: threw ${e.runtimeType}');
  }
}

int s0 = 1;
Future<void> main() async {
  await t('call init', () async {
    late int Function(int) f = log('in', (int x) => x);
    return f(await al('a', 3));
  });
  await t('await init', () async {
    late int x = log('in', 3);
    return await al('b', x) + x;
  });
  await t('unset', () async {
    late int? x;
    int? r() => x;
    if (s0 > 5) x = 1;
    await al('a', 1);
    return r();
  });
  await t('unset2', () async {
    late int x;
    void w() {
      x = 1;
    }

    w();
    await al('a', 1);
    return x;
  });
  await t('final rhs', () async {
    late final int x;
    Future<void> w() async {
      x = await al('rhs', 1);
    }

    await w();
    try {
      await w();
    } catch (e) {
      print('caught');
    }
    return x;
  });
  await t('loop', () async {
    var s = '';
    for (var i = 0; i < 2; i++) {
      late int? x;
      int? r() => x;
      if (i == 0) x = await al('v', 5);
      s += '${r()}';
    }
    return s;
  });
  await t('gen', () async {
    Iterable<int> g() sync* {
      late int x = log('gi', 4);
      yield x;
      yield x;
    }

    return g().toList();
  });
  await t('gen unset', () async {
    Iterable<int?> g() sync* {
      late int? x;
      int? r() => x;
      if (s0 > 5) x = 1;
      yield r();
    }

    return g().toList();
  });
}
