import 'main.dart' show C;

Object top() => const (C(10), 1);
Object named() => const (a: C(1), b: 'x');
Object nested() => const ((1, C.k(2)), (x: (C(3),)));
Map<Object, Object> inMap() => const {(1, 2): (C.k(3), 3)};
