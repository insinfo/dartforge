import 'main.dart';

// Another library: a subclass that overrides `area` with the same type, a
// class implementing Shape through noSuchMethod, and a mixin supplying `area`.
class Big extends Square {
  Big() : super(10);
  @override
  int area(int scale) => 1000 * scale;
}

class Ghost implements Shape {
  @override
  dynamic noSuchMethod(Invocation i) => -1;
}

mixin AreaMixin {
  int area(int scale) => 7 * scale;
}

class Mixed with AreaMixin {}
