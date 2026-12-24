import 'main.dart' show C;

const top = (C(10), 1);
Object named() => const (b: 'x', a: C(1));
const nested = ((1, C(20)), (x: (C(1 + 2),)));
const inList = [(1, C.k(1))];
