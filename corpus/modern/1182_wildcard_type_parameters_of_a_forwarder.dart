// requer-dart: 3.13
// Two type parameters named `_` in a method that only `noSuchMethod` answers.
abstract class I<T> {
  void test<_ extends T, _ extends T>();
}

class M implements I<String> {
  @override
  dynamic noSuchMethod(Invocation i) {
    print(i.typeArguments);
  }
}

void main() {
  M().test<String, Never>();
  final I<Object> i = M();
  try {
    i.test<String, int>();
  } on TypeError {
    print('TypeError');
  }
}
