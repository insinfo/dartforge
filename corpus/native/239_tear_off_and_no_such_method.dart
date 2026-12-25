// A call of a torn-off method that does not match its parameters throws
// `NoSuchMethodError`, even if the receiver has its own `noSuchMethod`.
class A {
  int plain(int x) => x;
  T gen<T extends num>(T x) => x;
  dynamic noSuchMethod(i) => 'mine ${i.memberName}';
}

class B extends A {
  int plain(int x, [int y = 1]) => x + y;
  T gen<T extends num>(T x, {T? z}) => x;
}

abstract class I {
  int missing(int a);
}

class M extends B implements I {}

void t(String n, Object? Function() f) {
  try {
    print('$n ${f()}');
  } on NoSuchMethodError catch (e) {
    print('$n NSM');
  } on TypeError catch (e) {
    print('$n $e');
  }
}

void main() {
  for (final a in [A(), B(), M()]) {
    final s = a.plain, gs = a.gen;
    dynamic p = s, g = gs, d = a;
    t('ok', () => p(1));
    t('extra', () => p(1, 2));
    t('extra 2', () => p(1, 2, 3));
    t('none', () => p());
    t('named', () => p(1, z: 1));
    t('type', () => p<int>(1));
    t('bad', () => p('a'));
    t('bad y', () => p(1, 'a'));
    t('g', () => g<int>(1));
    t('g named', () => g<int>(1, z: 2));
    t('g 2', () => g<int, int>(1));
    t('g wrong', () => g(1, y: 2));
    t('g bad', () => g<int>('a'));
    t('g bound', () => g<String>('a'));
    t('g bad z', () => g<int>(1, z: 1.5));
    t('g none', () => g(1, z: 1.5));
    t('apply', () => Function.apply(p, [1, 2, 3]));
    t('apply ok', () => Function.apply(p, [1]));
    dynamic q = d.plain;
    t('q', () => q());
    t('q ok', () => q(1));
    print(p.runtimeType);
    print(g.runtimeType);
  }
  I i = M();
  final m = i.missing;
  dynamic dm = m;
  t('missing', () => dm(1));
  t('missing none', () => dm());
  t('missing bad', () => dm('a'));
  t('missing type', () => dm<int>(1));
}
