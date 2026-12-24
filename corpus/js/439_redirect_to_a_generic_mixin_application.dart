// Redirecting factories to the constructors that generic mixin applications
// forward.
mixin M<X> {
  String get tag => '$X $runtimeType';
}

abstract class I<A, B> {
  String get tag;
  factory I(A a, B b) = E<B, A>.swap;
  factory I.one(A a, B b) = S<B, A>;
  factory I.named(A a, {B? b}) = N;
}

class P<T, U> {
  final Object? n;
  P(this.n);
  P.swap(U a, T b) : n = '$T $U $a $b';
}

class E<T, U> = P<T, U> with M<U> implements I<U, T>;

class S<T, U> extends E<T, U> {
  S(U a, T b) : super.swap(a, b);
}

class PN<X, Y> {
  final Y? y;
  PN(X a, {Y? b}) : y = b;
}

class N<X, Y> = PN<X, Y> with M<Y> implements I<X, Y>;
void main() {
  final i = I<int, String>(1, 's');
  print('${i.tag} ${(i as P).n}');
  print(I<int, String>.one(1, 's').tag);
  I<num, Object> Function(num, Object) f = I<num, Object>.new;
  print('${f(1, 2).tag}');
  final n = I<int, String>.named(1, b: 'x');
  print('${n.tag} ${(n as PN).y} ${I<int, String>.named(1).tag}');
}
