// The initializers of the fields of a class whose header declares the constructor see
// its parameters, which hide what the library declares with those names. Those of its
// superclass and of its mixins do not.
// requer-dart: 3.13
import 'dart:math' as math;

const x = 1;
const text = 'v$x';

class P(int x, var String math, {final Object c = const ['d']}) {
  final a = x + 1;
  final b = 'b$x$math';
  final f = () => x;
  final g = text;
}

class Plain {
  Plain(int x, String math);
  final seen = [x, math_()];
  final constant = const ['p$x'];
}

num math_() => math.max(x, 2);

mixin Mixed {
  final mixed = [x, math.max(x, 3)];
}

mixin class Header() {
  final pi = math.pi;
  final list = [x];
}

class Applied with Header {
  Applied(String math, int x);
}

class Extended extends Header {
  Extended(String math, int x);
}

class Q(final int y, int x, String math) extends Plain with Mixed {
  this : super(x, math);
  final d = y + x;
  final e = '$math$x';
}

enum E(final int y, [Object z = text]) {
  one(x);

  final w = y * 3;
  final t = '$z';
}

void main() {
  const x = 9, text = 'no';
  final p = P(3, 'm');
  print([p.a, p.b, p.f(), p.c, p.g, p.math, x, text]);
  final q = Q(5, 6, 'q');
  print([q.y, q.d, q.e, q.seen, q.constant, q.mixed]);
  final applied = Applied('m', 5), extended = Extended('m', 5);
  print([applied.pi, applied.list, extended.pi, extended.list]);
  print([E.one.w, E.one.y, E.one.t]);
}
