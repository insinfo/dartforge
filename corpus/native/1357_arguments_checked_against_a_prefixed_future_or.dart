// A method called with values of unknown type checks them against the `FutureOr` and the
// `Null` that it declares through the prefix of an import.
import 'dart:async' as a;
import 'dart:core';
import 'dart:core' as c;

class A {
  void accept(a.FutureOr<int> x) => print('accepted');
  a.FutureOr<T> back<T>(a.FutureOr<T> x) => x;
  c.Null none(c.Null x) => x;
}

class B extends A {
  @override
  void accept(a.FutureOr<int> x) => print('accepted by B');
}

class C<T> {
  void put(a.FutureOr<T> x) => print('put');
}

void attempt(void Function() f) {
  try {
    f();
  } on TypeError {
    print('refused');
  }
}

void main() {
  final dynamic b = B();
  final dynamic f = B().accept;
  final Object none = A().none;
  for (final dynamic x in [1, Future<int>.value(3), 'x', null]) {
    attempt(() => b.accept(x));
    attempt(() => f(x));
    attempt(() => print(b.back<Object>(x) == x));
    attempt(() => print(b.none(x)));
  }
  attempt(() => print(b.back<int>('q')));
  final C<Object?> c = C<int>();
  attempt(() => c.put(1));
  attempt(() => c.put(Future<int>.value(1)));
  attempt(() => c.put('a'));
  print('${f.runtimeType} ${none.runtimeType}');
}
