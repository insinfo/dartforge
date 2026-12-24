abstract class A {
  dynamic get g;
  dynamic f;
  Function get h;
  void m(int a);
  set s(int v);
  dynamic get _g;
  dynamic _f;
  void _m(int a);
  set _s(int v);
  final int _z = 1;
}

String t(Object? Function() f) {
  try {
    return 'value ${f()}';
  } catch (e) {
    return '${e.runtimeType} $e';
  }
}

void priv(dynamic d) {
  print(t(() => d._g(1)));
  print(t(() => d._f(1)));
  print(t(() => d._f(1, b: 3)));
  print(t(() => d._m()));
  print(t(() => d._m = 1));
  print(t(() => d._z = 1));
  print(t(() => d._s));
  print(t(() => d._s(1)));
  print(t(() => d._g = 3));
  print(t(() => d._nn = 3));
  print(t(() => d._nn));
  print(t(() => d._nn(3)));
}

/// Like [t], with only the type of the error.
String kind(Object? Function() f) {
  try {
    return 'value ${f()}';
  } catch (e) {
    return '${e.runtimeType}';
  }
}
