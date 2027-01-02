// A `dynamic` index is converted to the parameter that the type of the receiver shows,
// for the read and for the write of a compound assignment; the value that a pattern
// assigns keeps its own type.
import 'dart:async';

typedef F = int Function(int);

class K {
  int call(int x) => x;
}

abstract interface class I {
  num operator [](F key);
  void operator []=(F key, num value);
}

abstract interface class J {
  num operator [](Object? key);
  void operator []=(F key, num value);
}

class Wide implements I, J {
  num operator [](Object? key) {
    print('read');
    return 0;
  }

  void operator []=(Object? key, num value) {
    print('write');
  }
}

extension type View(Wide rep) implements I {}

extension type Mixed(Wide rep) implements J {}

void t(String name, void Function() f) {
  try {
    f();
    print('$name ok');
  } on TypeError {
    print('$name cast');
  }
}

void main() {
  final v = View(Wide());
  final m = Mixed(Wide());
  final dynamic d = K(), f = (int x) => x;
  t('read', () => v[d]);
  t('write', () => v[d] = 1);
  t('both', () => v[d]++);
  t('wide read', () => m[d]);
  t('narrow write', () => m[d] = 1);
  t('mixed', () => m[d]++);
  t('function', () => m[f] += 2);
  t('assigned', () {
    F g;
    final int n = ((g) = f);
    print(n);
  });
  t('future', () {
    FutureOr<int> x;
    final dynamic one = 1;
    final String s = ((x) = one);
    print(s);
  });
  t('promoted', () {
    F? g = f;
    final dynamic none = null;
    if (g != null) (g) = none;
  });
}
