// Trusted private `late` fields as plain properties that start as
// `undefined` in every generative constructor of the declaring class (the
// production profile; `DARTFORGE_JSPROD_LATE_PLAIN=0` keeps the accessors).
// The adversarial cases: a write by an overridden method called from the
// super constructor (the store of `undefined` must come first), a read by the
// super constructor of a field the initializer list wrote, a closure made in
// the constructor, initializing formals, super parameters, redirecting and
// factory constructors, a generic class, a field redeclared by a subclass, a
// `mixin class`, a private field of the same name in two libraries, and
// `late:check` and a library without the pragma, where the checks stay.
import 'l369_lib.dart';

// Another library: its `_p` is not `BaseOutra._p`, though both are private
// fields called `_p` (trusted here through the class).
@pragma('dart2js:late:trust')
class SubOutra extends BaseOutra {
  late int _p;
  late final String _q;
  SubOutra() {
    _q = 'q';
  }
  void poeSub(int v) => _p = v;
  int leSub() => _p;
  String get q => _q;
}

// No pragma in this library: the read before the write and the second write
// of a `late final` throw.
class SemPragma {
  late int _z;
  late final int _w;
  SemPragma();
  SemPragma.comLeitura() {
    erro(() => _z);
  }
  void poe() => _z = 2;
  void poeW(int v) => _w = v;
  int le() => _z;
  int leW() => _w;
}

void main() {
  for (final linha in roda()) {
    print(linha);
  }
  final o = SubOutra()
    ..poeBase(1)
    ..poeSub(2);
  print('${o.leBase()} ${o.leSub()} ${o.q}');
  o.poeBase(3);
  print('${o.leBase()} ${o.leSub()}');

  final s = SemPragma();
  print(erro(() => s.le()));
  s.poe();
  print(s.le());
  s.poeW(1);
  print(erro(() {
    s.poeW(2);
    return s.leW();
  }));
  print(s.leW());
  final s2 = SemPragma.comLeitura();
  print(erro(() => s2.le()));
}
