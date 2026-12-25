// `p.f<T>` of a library that was not loaded throws, as `p.f` does.
import 'dart:math' deferred as m;
import 'lib.dart' deferred as p;

void t(String what, Object? Function() f) {
  try {
    print('$what ${f()}');
  } on Error catch (e) {
    print('$what ${e.runtimeType}');
  }
}

void all() {
  t('m.max()', () => m.max(1, 2));
  t('m.max<int>', () => (m.max<int>)(3, 4));
  t('m.pi', () => m.pi > 3);
  t('p.id<int>', () => (p.id<int>)(5));
  t('p.id<int>()', () => p.id<int>(5));
  t('p.C.same<int>', () => (p.C.same<int>)(7));
  t('p.v', () => p.v);
  t('p.v=', () => p.v = 3);
}

void main() async {
  all();
  await m.loadLibrary();
  await p.loadLibrary();
  all();
}
