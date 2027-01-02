class Hidden {
  String _secret(int x) => 'Hidden $x';
  String get _mark => 'Hidden';
}

mixin class Hides implements Hidden {
  dynamic noSuchMethod(Invocation i) => 'nothing';
}

class Near extends Object with Hides {}

String ask(Hidden h) {
  String one(Object? Function() body) {
    try {
      return '${body()}';
    } on NoSuchMethodError {
      return 'NoSuchMethodError';
    }
  }

  return [
    one(() => h._secret(1)),
    one(() => h._mark),
    one(() => (h as dynamic)._secret(2)),
    one(() => h._secret is String Function(int)),
  ].join(', ');
}
