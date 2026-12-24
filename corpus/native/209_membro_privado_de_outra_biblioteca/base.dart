class A<T> {
  T? _f;
  void _m(T v) {}
  int _g(int x, {int? y}) => 1;
  int get _q => 1;
  set _s(int v) {}
  final int _z = 1;
}

String attempt(Object? Function() f) {
  try {
    return 'value ${f()}';
  } on TypeError catch (e) {
    return 'TypeError: $e';
  } on NoSuchMethodError {
    return 'NoSuchMethodError';
  }
}

void typed(A<Object> a) {
  print(attempt(() => a._f));
  print(attempt(() => a._f = 's'));
  print(attempt(() => a._f = 1));
  print(attempt(() => a._m('s')));
  print(attempt(() => a._m(1)));
  print(attempt(() => a._g(1, y: 2)));
  print(attempt(() => a._q));
  print(attempt(() => a._s = 2));
  print(attempt(() => a._z));
  print(attempt(() => a._m is Function));
  print(attempt(() {
    final f = a._g;
    return f(1);
  }));
}

void dynamically(dynamic a) {
  print(attempt(() => a._f));
  print(attempt(() => a._f = 's'));
  print(attempt(() => a._m('s')));
  print(attempt(() => a._m()));
  print(attempt(() => a._m(1, 2)));
  print(attempt(() => a._g('s')));
  print(attempt(() => a._g(1, z: 1)));
  print(attempt(() => a._m is Function));
  print(attempt(() => a._q));
  print(attempt(() => a._missing));
  print(attempt(() => a._missing(1)));
  print(attempt(() => a._z = 1));
}
