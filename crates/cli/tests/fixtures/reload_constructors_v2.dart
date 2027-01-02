import 'dart:async';

final saved = <String, Function>{};

String t(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return e is String ? 'threw $e' : '${e.runtimeType}';
  }
}

class More {
  final String a = 'a';
  final int x;
  final String b = 'b';
  More() : x = 2;
  String toString() => 'More $a $x $b';
}

class Same {
  final int x;
  Same() : x = 2;
  String toString() => 'Same $x';
}

class Arity {
  final String y = 'y';
  final int x;
  Arity(int v, int w) : x = v + w;
  String toString() => 'Arity $y $x';
}

abstract class Abstract {
  String y = 'y';
  int x = 1;
  String toString() => 'Abstract $y $x';
}

class Child extends Abstract {}

void main() {
  print('main');
  Timer.periodic(Duration(milliseconds: 20), (t) => tick());
}

void tick() {
  print('v2 ${Child()} ${[for (final f in saved.values) t(() => f())]}');
}
