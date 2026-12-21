// `late final` fields without an initializer under `@pragma('dart2js:late:trust')`
// keep the plain setter in production (no second-write check), as in dart2js.
// The trusted fields are written once; the adversarial ones must still throw
// `LateError` on the second write: `late:check` on the field or on the class
// (over a trusted library), `late:check` on a field of a trusted class, and a
// library without the pragma (private and public fields, and a write from
// another library).
import 'l360_lib.dart';

@pragma('dart2js:late:trust')
class Confiada {
  late final int _q;
  @pragma('dart2js:late:check')
  late final int _r;

  void poe() => _q = 1;
  void poeR(int v) => _r = v;
  int le() => _q;
  int leR() => _r;
}

class SemPragma {
  late final int _w;
  late final String pub;
  void poeW(int v) => _w = v;
  int leW() => _w;
}

void main() {
  for (final linha in roda()) {
    print(linha);
  }
  final c = Confiada()
    ..poe()
    ..poeR(1);
  print('${c.le()} ${c.leR()}');
  print(erro(() {
    c.poeR(2);
    return c.leR();
  }));

  final s = SemPragma()..poeW(1);
  print(erro(() {
    s.poeW(2);
    return s.leW();
  }));
  s.pub = 'a';
  print(erro(() {
    s.pub = 'b';
    return s.pub;
  }));
  print('${s.leW()} ${s.pub}');

  final u = Uma()..cria(9);
  u.nome = 'outra';
  print(u.le());
}
