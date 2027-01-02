// requer-dart: 3.13
// A type parameter `_` has no name: a `_` in its scope is the type of the library, also
// in the types that a body writes.
typedef _ = int;

void consume<T>(int value) {}

String attempt(dynamic f, Object? argument) {
  try {
    f(argument);
    return 'called';
  } on TypeError {
    return 'refused';
  }
}

class C<_> {
  void put(List<_> x) {}
  Object made() => (List<_> x) {};
  Object? cast(Object? x) => x as _;
  bool test(Object? x) => x is _;
  Type get literal => List<_>;
  static List<_> only(_ x) => [x];
  String caught(Object thrown) {
    try {
      throw thrown;
    } on _ catch (e) {
      return 'on $e';
    } catch (e) {
      return 'other $e';
    }
  }

  List<Object?> written(Object value) {
    const List<_> constant = <_>[1];
    return [
      <_, _>{1: 2} is Map<int, int>,
      (1, 2) is (_, _),
      switch (value) {
        _() => 'int',
        _ => 'not int',
      },
      List<_>.filled(1, 7) is List<int>,
      (constant as Object) is List<String>,
    ];
  }
}

mixin M<_> {
  Object get made => <_>[];
}

class D with M<String> {}

enum F<_> {
  only<String>();

  Object get made => <_>[];
}

extension type X<_>(_ value) {
  Object get made => <_>[value];
}

extension E<_> on List<_> {
  Object made() => (List<_> x) {};
}

class Names<_, _, T extends List<_>> {
  Object made() =>
      <U extends _>(T x, U y) => <_>[y];
}

void top<_>(void callback<_>(_ value), _ value) => callback(value);

void main() {
  print([
    attempt((void callback<_>(_ value)) {}, consume),
    attempt((void Function<_>(_ value) callback) {}, consume),
  ]);
  final Object list = (void callback<_>(List<_> value)) {};
  print([
    list is void Function(void Function<T>(List<int>)),
    list is void Function(void Function<T>(List<T>)),
  ]);
  void old(void callback<_>(_ value)) => callback<String>(1);
  void full(void Function<_>(_ value) callback) => callback<String>(2);
  old(<T>(int value) => print('$T $value'));
  full(<T>(int value) => print('$T $value'));
  top<String>(<T>(int value) => print('$T $value'), 3);
  print([attempt(old, consume), attempt(full, consume)]);

  T own<_, T>(List<_> x, T t) => t;
  final Object o = own;
  print(o is T Function<S, T>(List<int>, T));
  print(own<String, double>([1], 2.5));
  final Object l = <_>(_ x) => <_>[x];
  print([l is List<int> Function<S>(int), l is List<S> Function<S>(S)]);
  Object made<_>() => <_>[];
  print(made<String>() is List<int>);
  final Object bound = <T extends _>(T x) => x;
  print([bound is T Function<T extends int>(T), bound is T Function<T>(T)]);

  final c = C<String>();
  print([
    c.made() is void Function(List<int>),
    c.made() is void Function(List<String>),
    c.cast(1),
    attempt(c.cast, 'text'),
    c.test(1),
    c.test('text'),
  ]);
  print([c.literal, C.only(2), c.caught(3), c.caught('text')]);
  print([...c.written(4), ...c.written('text')]);
  print([
    D().made is List<int>,
    F.only.made is List<int>,
    X<String>(5).made is List<int>,
  ]);
  print(E<String>([1]).made() is void Function(List<int>));
  print(
    Names<String, double, List<int>>().made()
        is List<int> Function<U extends int>(List<int>, U),
  );
  final _ n = 5;
  print(n);
}
