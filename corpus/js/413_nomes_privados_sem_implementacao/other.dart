import 'main.dart';

class Far implements A {
  Far(this.own);
  @override
  int own;
}

/// The names are its own.
class Named implements Other {
  Named(this.own);
  @override
  int own;
  String get _big => 'big';
  String _x = 'x';
  final List<String> _list = ['a'];
  String text() => '$_big $_x $_list';
}

/// It inherits the members of `A`, and implements it too.
class Below extends A implements Far {
  Below(super.own);
}

/// Its `noSuchMethod` does not see a private name of the other library.
class Answers implements Other {
  Answers(this.own);
  @override
  int own;
  @override
  dynamic noSuchMethod(Invocation i) => 'answered';
}
