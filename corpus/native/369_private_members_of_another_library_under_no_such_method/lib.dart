// The private members, and the accesses to them.
abstract class Setter {
  set _a(num v);
}

abstract class Everything {
  num get _g;
  set _s(num v);
  num _m(num v);
}

mixin FinalField {
  final int _a = 5;
}

/// Concrete, with a `noSuchMethod`: it forwards, and its subclasses inherit that.
class Forwards implements Everything {
  @override
  dynamic noSuchMethod(Invocation i) => 7;
}

/// Abstract: it forwards nothing.
abstract class AbstractForwards implements Everything {
  @override
  dynamic noSuchMethod(Invocation i) => 8;
}

String attempt(Object? Function() f) {
  try {
    return '${f()}';
  } on NoSuchMethodError {
    return 'NoSuchMethodError';
  }
}

void setter(String name, Setter o) {
  final dynamic d = o;
  print('$name ${attempt(() => o._a = 1)} ${attempt(() => d._a = 2)}');
  print('$name ${attempt(() => d._a)}');
}

void everything(String name, Everything o) {
  final dynamic d = o;
  print('$name ${attempt(() => o._g)} ${attempt(() => d._g)}');
  print('$name ${attempt(() => o._s = 1)} ${attempt(() => d._s = 2)}');
  print('$name ${attempt(() => o._m(1))} ${attempt(() => d._m(2))}');
}
