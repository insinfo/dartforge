// Closures with a signature whose text ends close to a letter outside ASCII.
// The production profile looks at the 48 bytes before the signature's recipe,
// and that point can fall inside a letter: with one closure of each length, at
// least one of them does.

String chama(String Function(String) f, String s) => f(s);

void main() {
  final fs = <String Function(String)>[
    (s) => '$s ação',
    (s) => '$s éééééééééééééééééééééééééééééé',
    (s) => '$s ééééééééééééééééééééééééééééééa',
    (s) => '$s 日本語日本語日本語日本語日本語日本語日本語日本語',
    (s) => '$s 日本語日本語日本語日本語日本語日本語日本語日本語a',
    (s) => '$s 日本語日本語日本語日本語日本語日本語日本語日本語ab',
    (s) => '$s 😀😀😀😀😀😀😀😀😀😀😀😀😀😀',
    (s) => '$s 😀😀😀😀😀😀😀😀😀😀😀😀😀😀a',
    (s) => '$s 😀😀😀😀😀😀😀😀😀😀😀😀😀😀ab',
    (s) => '$s 😀😀😀😀😀😀😀😀😀😀😀😀😀😀abc',
  ];
  for (final f in fs) {
    print(chama(f, 'olá'));
  }
  Object g = (String s) => '$s ééééééééééééééééé';
  print(g is String Function(String));
  print(g is int Function(String));
  print(fs[0].runtimeType == fs[1].runtimeType);
}
