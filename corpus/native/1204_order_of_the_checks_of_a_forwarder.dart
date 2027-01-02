// A covariant parameter is checked after the others, whichever interface of the class that
// passes the call to `noSuchMethod` makes it so.
abstract class Plain {
  void f(String first, int second);
}

abstract class Closing {
  void f(covariant String first, int second);
}

class PlainFirst implements Plain, Closing {
  @override
  dynamic noSuchMethod(Invocation i) => null;
}

class ClosingFirst implements Closing, Plain {
  @override
  dynamic noSuchMethod(Invocation i) => null;
}

abstract class Both<T> {
  void f(T first, covariant String second, int third);
  void g(covariant String first, T second);
}

class BothForwarded implements Both<double> {
  @override
  dynamic noSuchMethod(Invocation i) => null;
}

void failing(void Function() f) {
  try {
    f();
  } on TypeError catch (e) {
    print('$e'.split(' of ').last);
  }
}

void main() {
  for (final dynamic o in [PlainFirst(), ClosingFirst()]) {
    failing(() => o.f(1, 'two'));
    failing(() => o.f(1, 2));
  }
  final dynamic both = BothForwarded();
  failing(() => both.f('one', 2, 'three'));
  failing(() => both.f('one', 2, 3));
  failing(() => both.f(1.5, 2, 3));
  failing(() => both.g(1, 'two'));
  failing(() => both.g('one', 'two'));
}
