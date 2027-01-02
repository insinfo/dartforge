class Hidden {
  int _secret() => 1;
  int get _field => 2;
  set _written(int x) => print('written $x');
}

int call(Hidden h) => h._secret();

int read(Hidden h) => h._field;

void write(Hidden h) => h._written = 3;

Object tearOff(Hidden h) => h._secret;

/// Its library sees the names: the class answers them.
class Concrete implements Hidden {
  @override
  dynamic noSuchMethod(Invocation i) => 42;
}

/// No object is exactly of these: a class of another library answers, and does not see the
/// names.
sealed class Sealed implements Hidden {
  @override
  dynamic noSuchMethod(Invocation i) => 42;
}

abstract class Abstract implements Hidden {
  @override
  dynamic noSuchMethod(Invocation i) => 42;
}

abstract class Between extends Sealed {}

class Inside extends Sealed {}
