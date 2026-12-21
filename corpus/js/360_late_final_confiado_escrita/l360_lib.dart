// A library under `@pragma('dart2js:late:trust')`: the second write of a
// `late final` field without an initializer goes unchecked (undefined
// behaviour, as in dart2js), so nothing here writes a trusted field twice.
// Every field that must still throw on the second write is excluded from the
// trust by `late:check` on the field or on the class.
@pragma('dart2js:late:trust')
library;

// Trusted: written once, read many times, private and public.
class Uma {
  late final int _a;
  late final String nome;
  late final List<int> _l;

  void cria(int a) {
    _a = a;
    _l = [a];
  }

  String le() => '$_a $nome ${_l.length} $_a';
}

// `late:check` on the field wins over the library: the second write throws,
// private and public.
class CampoChecado {
  @pragma('dart2js:late:check')
  late final int _c;
  @pragma('dart2js:late:check')
  late final int pub;

  void poe(int v) => _c = v;
  int le() => _c;
}

// `late:check` on the class wins over the library, public field.
@pragma('dart2js:late:check')
class ClasseChecada {
  late final int pub;
}

// A setter that overrides a trusted field and calls the super setter once.
class Pai {
  late final int x;
}

class Filho extends Pai {
  @override
  set x(int v) {
    super.x = v + 1;
  }
}

// A trusted field of a mixin and of a generic class.
mixin M {
  late final int _m;
  void poeM(int v) => _m = v;
  int leM() => _m;
}

class ComM with M {}

class Caixa<T> {
  late final T valor;
}

String erro(Object? Function() f) {
  try {
    return '${f()}';
  } on Error {
    return 'LateError';
  }
}

List<String> roda() {
  final out = <String>[];
  final u = Uma()
    ..cria(3)
    ..nome = 'u';
  out.add(u.le());

  final c = CampoChecado()..poe(1);
  out.add('${c.le()}');
  out.add(erro(() {
    c.poe(2);
    return c.le();
  }));
  c.pub = 5;
  out.add(erro(() {
    c.pub = 6;
    return c.pub;
  }));
  out.add('${c.pub}');

  final k = ClasseChecada()..pub = 7;
  out.add(erro(() {
    k.pub = 8;
    return k.pub;
  }));
  out.add('${k.pub}');

  final f = Filho()..x = 10;
  out.add('${f.x}');

  final m = ComM()..poeM(4);
  out.add('${m.leM()}');

  final cx = Caixa<String?>()..valor = null;
  out.add('${cx.valor}');
  return out;
}
