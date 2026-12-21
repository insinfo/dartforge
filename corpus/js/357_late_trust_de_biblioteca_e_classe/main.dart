// `@pragma('dart2js:late:trust')` on a library and on a class, as dart2js
// reads it (the nearest annotation wins): private `late` fields without an
// initializer may become plain properties (`DARTFORGE_JSPROD_LATE_PLAIN=1`).
// The cases where a plain property would be wrong: a field overridden by a
// getter or by a field, `super` access, implementations by getter and by
// `noSuchMethod`, a mixin's field, an initializer (runs once), `late:check`
// on the field or on the class (must still throw), and a library without
// the pragma.
import 'l357_lib.dart';

@pragma('dart2js:late:trust')
class Confiada {
  late int _q;
  late final String _r;

  void poe() {
    _q = 1;
    _r = 'r';
  }

  String le() => '$_q $_r';
}

// No pragma in this library: the checks stay.
class SemPragma {
  late int _z;
  late final int _w;
  void poe() => _z = 2;
  void poeW(int v) => _w = v;
  int le() => _z;
  int leW() => _w;
}

void main() {
  for (final linha in roda()) {
    print(linha);
  }
  final c = Confiada()..poe();
  print(c.le());

  final s = SemPragma();
  print(erro(() => s.le()));
  s.poe();
  print(s.le());
  s.poeW(1);
  print(erro(() {
    s.poeW(2);
    return s.leW();
  }));
}
