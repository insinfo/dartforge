// A dynamic call that gives a method another number of type arguments goes to
// `noSuchMethod`, whatever its values are: also where the method is the forwarder of
// a class that does not implement it.
class Base {
  String m(Object? x) => 'base';
}

class Child extends Base {
  @override
  String m(covariant String x) => 'entered';
  @override
  dynamic noSuchMethod(Invocation invocation) =>
      'fallback ${invocation.typeArguments} ${invocation.positionalArguments}';
}

class Plain {
  String m(String x) => 'plain';
  String g<T extends num>(String x) => 'g $T';
}

extension type Name(String value) {}

abstract class Interface {
  String m(String x);
  String n(Name x);
  String g<T extends num>(String x, [int y]);
}

class Mock implements Interface {
  @override
  dynamic noSuchMethod(Invocation invocation) =>
      'mock ${invocation.typeArguments} ${invocation.positionalArguments}';
}

void run(Object? Function() f) {
  try {
    print(f());
  } on TypeError {
    print('TypeError');
  } on NoSuchMethodError {
    print('NoSuchMethodError');
  }
}

void main() {
  final List<dynamic> objects = [Child(), Plain(), Mock()];
  for (final d in objects) {
    for (final Object? v in ['x', 42, null]) {
      run(() => d.m<int>(v));
      run(() => d.m(v));
      run(() => d.m<int, int>(v, v));
    }
  }
  for (final d in objects.skip(1)) {
    for (final Object? v in ['x', 42]) {
      run(() => d.g<int, int>(v));
      run(() => d.g<int>(v));
      run(() => d.g<String>(v));
      run(() => d.g(v));
    }
  }
  final dynamic mock = objects.last;
  run(() => mock.n<int>('x'));
  run(() => mock.n<int>(42));
}
