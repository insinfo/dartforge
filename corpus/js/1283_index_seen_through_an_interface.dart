// An index converted to the parameter that the type of the receiver shows: an extension
// type may implement an interface whose operator takes less than that of the object.
typedef F = int Function(int);

T id<T>(T x) => x;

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
    print('read ${key is F} ${key is K}');
    return 0;
  }

  void operator []=(Object? key, num value) {
    print('write ${key is F} ${key is K} $value');
  }
}

extension type View(Wide rep) implements I {}

extension type Mixed(Wide rep) implements J {}

class Last<T> {
  T? last;
  int operator [](T key) {
    last = key;
    return 1;
  }

  void operator []=(T key, int value) {
    last = key;
  }
}

void main() {
  final v = View(Wide());
  final k = K();
  v[k];
  v[k] = 1;
  v[k] += 2;
  v[k]++;
  v[id];
  v[id] = 3;
  v[id]--;
  View? n = v;
  n?[k];
  n?[k] = 4;
  final m = Mixed(Wide());
  m[k];
  m[k] = 5;
  m[id] = 6;
  final dynamic f = (int x) => x;
  v[f];
  v[f] += 7;
  m[f] += 8;
  final last = Last<F>();
  last[k];
  print(last.last is K);
  last[k] = 1;
  print(last.last is K);
  last[id]++;
  print(last.last!(9));
}
