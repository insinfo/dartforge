// The value of a type is its representation: an extension type is the type it is
// on, wherever it is written.
extension type X(int v) {}
extension type Y<T>(List<T> v) {}
extension type Z(X v) {}
extension type const W<K, V>(Map<K, Y<V>> v) {}
extension type P((int, X) v) {}
extension type F(X Function(Y<X>) v) {}
typedef A = X;
typedef B<T> = Y<T>;
class C<T> {
  Type get type => T;
  @override
  String toString() => 'C<$T>';
}

Type of<T>() => T;
Type list<T>() => Y<T>;

class Names {
  static const all = [X, Y<int>, Z];
  final Type t;
  const Names([this.t = X]);
}

enum E {
  a(X),
  b(Y<String>);

  final Type t;
  const E(this.t);
}

void main() {
  print(X);
  print('$X ${X}');
  Type t = X;
  print(t);
  print([X].first == int);
  print(identical(X, int));
  print((X).hashCode == (int).hashCode);
  print((X).toString());
  print(Y<int>);
  print('$t ${Y<int>} ${Y<X>} ${Z} ${W<String, Z>}');
  print([A, B<X>, B<List<Y<X>>>]);
  print([P, F]);
  print(Names.all);
  print(const Names().t == int);
  print(E.values.map((e) => e.t).toList());
  print([of<X>(), of<Y<X>>(), of<List<X>>(), list<X>(), list<Z>()]);
  print([C<X>(), C<Y<Z>>().type, C<X>]);
  print(C<X>().runtimeType == C<int>);
  print({X: 1, Y<int>: 2}[int]);
  print({X: 1, Y<int>: 2}[List<int>]);
  print(switch (int) { == X => 'same', _ => 'other' });
  const same = X == int;
  print(same);
}
