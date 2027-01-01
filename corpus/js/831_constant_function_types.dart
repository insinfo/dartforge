// Two generic function types that differ only in the names of their type parameters are one type,
// also where a constant is evaluated: `==`, `identical` and the text of a constant string.
typedef A = R Function<R>(R);
typedef B = X Function<X>(X);
typedef Outer1 = S Function<S>(R, S) Function<R>(R);
typedef Outer2 = Y Function<Y>(X, Y) Function<X>(X);
typedef Bound1 = void Function<T extends num>(T);
typedef Bound2 = void Function<U extends num>(U);
typedef Other = void Function<U extends int>(U);
typedef Never1 = T Function<T extends Never>(T);
typedef Never2 = Never Function<T extends Never>(Never);

const same = A == B;
const one = identical(A, B);
const text = '${A == B} ${identical(Outer1, Outer2)} ${Bound1 == Other}';
const chosen = identical(Bound1, Bound2) ? 'one type' : 'two types';

class Pair {
  final Type a;
  const Pair(this.a);
}

void main() {
  print('$same $one $text $chosen');
  print('${A == B} ${A != B} ${identical(A, B)}');
  print('${Outer1 == Outer2} ${Bound1 == Bound2} ${Bound1 == Other}');
  print('${Never1 == Never2}');
  print(A == B);
  print(identical(const Pair(A), const Pair(B)));
}
