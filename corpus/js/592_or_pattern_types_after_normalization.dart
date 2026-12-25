// sdk-wrong: UP45, patterns specification, "Pattern variable sets": the variables of the two sides of `||` have equal types when they are "structurally equivalent after `NORM()`", and `NORM(FutureOr<Object?>)` is `Object?`. The front end of 3.6.2 and 3.14.5 compares them before.
import 'dart:async';

void test(Object? v) {
  if (v case (FutureOr<Object?> x, 1) || (Object? x, 2)) print(x);
  if (v case [FutureOr<Object> x] || [Object x]) print(x);
}

void main() {
  test((1, 1));
  test(('a', 2));
  test([3]);
  test([null]);
}
