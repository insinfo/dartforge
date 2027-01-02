// requer-dart: 3.13
// The class is named `_`: a type parameter `_` does not hide it. And each type argument
// of a dynamic call answers to the bound of its own parameter, when several are `_`.
class C<_> {
  C.g();
  factory C() = _;
  factory C.h() = _.named;
  factory C.i() => _();
}

class _ extends C<Never> {
  _() : super.g();
  _.named() : super.g();
}

class K<_> {
  const K.g();
  const factory K() = N<_>;
  static Type of() => _;
  Object make() => _();
  bool test(Object x) => x is _;
}

class N<T> extends K<Never> {
  const N() : super.g();
}

void two<_ extends num, _ extends String>() => print('two');

class D {
  void two<_ extends num, _ extends String>() => print('method');
}

extension on int {
  void Function<_ extends num, _ extends String>() get torn => _two;
  void _two<_ extends num, _ extends String>() => print('extension $this');
}

String attempt(void Function() call) {
  try {
    call();
    return 'called';
  } on TypeError {
    return 'refused';
  }
}

void main() {
  print([C<int>() is _, C<int>.h() is _, C<int>.i() is _]);
  print([const K<String>() is N<_>, const K<String>() is N<String>]);
  print(K.of() == C<int>().runtimeType);
  print([
    K<String>.g().make() is _,
    K<String>.g().test(C<int>()),
    K<String>.g().test('text'),
  ]);
  final Object closure = <_, _>(List<_> a) => 1;
  print(closure is int Function<A, B>(List<_>));
  T local<_, _, T extends _>(T x) => x;
  print(local<String, double, _>(C<int>() as _) is _);

  void nested<_ extends num, _ extends String>() => print('local');
  final calls = <dynamic>[
    two,
    D().two,
    5.torn,
    nested,
    <_ extends num, _ extends String>() => print('closure'),
  ];
  for (final f in calls) {
    print([
      attempt(() => f<int, String>()),
      attempt(() => f<String, String>()),
      attempt(() => f<int, int>()),
    ]);
  }
  final dynamic d = D();
  print(attempt(() => d.two<int, String>()));
  print(attempt(() => d.two<int, int>()));
}
