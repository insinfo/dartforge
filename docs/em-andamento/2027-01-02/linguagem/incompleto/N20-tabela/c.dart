// The error of a call that does not match a constructor torn off through an
// alias names the function of the alias, or the constructor when it is the
// class's.
class G<T> {
  final T? v;
  G([this.v]);
  G.n(this.v);
}

class A {
  A([int i = 1]);
}

extension type X<T>(T v) {
  X.n(this.v);
}
typedef B1<T extends num> = G<T>;
typedef L1<T> = G<List<T>>;
typedef U1<T> = A;
typedef Same<T> = G<T>;
typedef XB<T extends num> = X<T>;

void attempt(void Function() f) {
  try {
    f();
  } on NoSuchMethodError catch (e) {
    print('$e'.replaceAll(RegExp('@[0-9]+'), ''));
  }
}

void main() {
  G<int> Function() context = B1.new;
  A Function() contextA = U1<int>.new;
  for (final dynamic f in [
    B1.new, B1.n, L1.new, U1.new, Same.new, XB.new, XB.n, X.new, X.n, //
    B1<int>.new, U1<int>.new, X<int>.new, X<int>.n, context, contextA
  ]) {
    attempt(() => f(1, 2));
    attempt(() => f<int, int>(1));
  }
}
