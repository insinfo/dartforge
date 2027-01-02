// Closures of the first version that make objects of classes whose constructors left,
// took another parameter, or became those of an abstract class, in the second one.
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
  final int x;
  More.gone() : x = 1;
  More() : x = 2;
  String toString() => 'More $x';
}

class Same {
  final int x;
  Same.gone() : x = 1;
  Same() : x = 2;
  String toString() => 'Same $x';
}

class Arity {
  final int x;
  Arity(int v) : x = v;
  String toString() => 'Arity $x';
}

class Abstract {
  int x = 1;
  String toString() => 'Abstract $x';
}

void main() {
  print('main');
  saved['more'] = () => More.gone();
  saved['same'] = () => Same.gone();
  saved['arity'] = () => Arity(1);
  saved['abstract'] = () => Abstract();
  for (final f in saved.values) f();
  Timer.periodic(Duration(milliseconds: 20), (t) => tick());
}

void tick() {
  print('v1 ${saved.length} ${[for (final f in saved.values) t(() => f())]}');
}
