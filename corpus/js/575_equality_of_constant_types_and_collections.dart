// Equality and identity of constants: types up to normalization, collections with their
// type arguments, maps and sets with their order.
import 'dart:async';
typedef A = FutureOr<Object>;
typedef B = Object;
typedef C = FutureOr<Object?>;
typedef D = Object?;
typedef R1 = (int, {String a, int b});
typedef R2 = (int, {int b, String a});
typedef F1 = T Function<T extends Object?>(T);
typedef F2 = U Function<U>(U);
typedef F3 = U Function<U extends dynamic>(U);
typedef F4 = U Function<U extends void Function()>(U);
class K<T> { const K(); }
const e = [A == B, C == D, R1 == R2, F1 == F2, F2 == F3, F3 == F1, F1 == F4];
const i = [
  identical(const <int>[], const <num>[]),
  identical(const <F1>[], const <F2>[]),
  identical(const K<F1>(), const K<F2>()),
  identical(const K<A>(), const K<B>()),
  const <int>[] == const <num>[],
  const <int>{1} == const <num>{1},
  const {1, 2} == const {2, 1},
  const {1: 1} == const <num, num>{1: 1},
  const {1: 1, 2: 2} == const {2: 2, 1: 1},
  const (1, 2) == const (1, 2),
  K<int>() == K<int>(),
  K<int>() == K<num>(),
];
void main() {
  print(e);
  print(i);
  print([A == B, C == D, R1 == R2, F1 == F2, F2 == F3, F3 == F1, F1 == F4]);
  print(identical(const <F1>[], const <F2>[]));
  print(identical(const K<F1>(), const K<F2>()));
  print(identical(const K<A>(), const K<B>()));
  print(identical(const {1: 1, 2: 2}, const {2: 2, 1: 1}));
  print(identical(const {1, 2}, const {2, 1}));
}
