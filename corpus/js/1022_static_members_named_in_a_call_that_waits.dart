// The static members, constructors and helpers of the SDK that a call names
// stay in the program when something in the call waits (`print({await w(1), 2})`
// lost the constructor of the set).
import 'dart:async';
import 'dart:collection';

Future<T> w<T>(T v) async => v;

class C {
  static int f(int a) => a + 1;
  static int g<T>(T a, {int b = 0}) => b;
  static int Function(int) h = (x) => x * 2;
  static int get i => 5;
  static set j(int v) => print('j$v');
  C.named(this.v);
  factory C.fac(int v) => C.named(v + 1);
  final int v;
}

class N {
  dynamic noSuchMethod(Invocation i) =>
      '${i.memberName == #foo} ${i.positionalArguments} ${i.namedArguments.length}';
}

extension X on int {
  static int s(int a) => a - 1;
  int m(int o) => this * o;
}

mixin M {
  static int q(int a) => a * 3;
}

enum Z {
  a,
  b;

  static Z of(int i) => values[i];
}

Future<void> t(String n, Future<Object?> Function() f) async {
  try {
    print('$n ${await f()}');
  } catch (e) {
    print('$n failed');
  }
}

Future<void> main() async {
  await t('static', () async => C.f(await w(1)));
  await t('generic', () async => C.g<int>(await w(1), b: await w(3)));
  await t('field', () async => C.h(await w(4)));
  await t('setter', () async {
    C.j = await w(5);
    return C.i;
  });
  await t('named', () async => C.named(await w(6)).v);
  await t('factory', () async => C.fac(await w(7)).v);
  await t('extension', () async => X.s(await w(8)) + 2.m(await w(3)));
  await t('mixin', () async => M.q(await w(8)));
  await t('enum', () async => Z.of(await w(1)).name);
  await t('set', () async => {await w(1), 2});
  await t('set typed', () async => <num>{2, await w(1), 2});
  await t(
      'set spread',
      () async => {
            ...await w([1, 2]),
            3
          });
  await t('empty set', () async => <int>{}..add(await w(3)));
  await t('list', () async => [await w(1), 2]);
  await t(
      'list spread',
      () async => [
            0,
            ...await w([1, 2]),
            if (await w(true)) 9,
            for (var i in await w([5])) i
          ]);
  await t('map', () async => {'a': await w(1), await w('b'): 2});
  await t(
      'map spread',
      () async => {
            ...await w({'a': 1}),
            'c': await w(3)
          });
  await t('nsm', () async {
    dynamic n = N();
    return n.foo(await w(1), b: await w(2));
  });
  await t('stream', () async {
    var s = 0;
    await for (final x in Stream.fromIterable(await w([1, 2]))) {
      s += x + await w(1);
    }
    return s;
  });
  await t('late', () async {
    late int x;
    if (await w(false)) x = 1;
    return x + await w(1);
  });
  await t('error', () async => throw StateError(await w('no')));
  await t(
      'switch', () async => switch (await w(3)) { 3 => await w('three'), _ => 'other' });
  await t('record', () async => (await w(1), a: await w(2)));
  await t('list of', () async => List.filled(await w(2), await w('x')));
  await t(
      'hash', () async => LinkedHashMap.fromEntries([MapEntry(await w(1), await w(2))]));
  await t('duration', () async => Duration(seconds: await w(2)).inMilliseconds);
  await t('parse', () async => int.parse(await w('12')) + num.parse(await w('1')));
  await t('future', () async => await Future.value(await w(3)));
  await t('wait', () async => await Future.wait([w(1), w(await w(2))]));
  await t('uri', () async => Uri.parse(await w('http://a/b')).path);
  await t('string', () async => String.fromCharCodes(await w([65, 66])));
  await t('datetime', () async => DateTime.utc(await w(2020), await w(2)).month);
  await t('regexp', () async => RegExp(await w('a+')).stringMatch(await w('baa')));
}
