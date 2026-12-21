// A library under `@pragma('dart2js:late:trust')`, as the generated views
// are. Every read here happens after a write (no undefined behaviour under
// trust), except where `late:check` on the field or on the class wins over
// the library and the read must throw `LateError`.
@pragma('dart2js:late:trust')
library;

int inits = 0;

int conta() => ++inits;

// The shape of a generated view: private `late final` set once in `cria`,
// `late` with an initializer (keeps its getter, runs once), nullable `late`.
class Vista {
  late final Object _e1;
  late int _n;
  late String? _s;
  late final List<int> _l;
  late int _comInit = conta();
  int _b = 0;

  void cria(Object e) {
    _e1 = e;
    _n = 1;
    _s = null;
    _l = [1, 2];
  }

  void troca() {
    _n += 2;
    _s = 'x';
    _l.add(3);
    _b++;
  }

  String le() => '$_e1 $_n $_s ${_l.length} $_comInit $_comInit $_b';
}

// A subclass of the same library overrides the private field with a getter:
// the field stays an accessor pair (the setter writes the storage of `Base`).
class Base {
  late int _v;
  void poe(int x) => _v = x;
  int le() => _v;
}

class Sub extends Base {
  @override
  int get _v => 99;
}

// A field that overrides another: both stay accessors, `super._x` reaches
// the storage of `Pai`.
class Pai {
  late int _x;
}

class Filho extends Pai {
  @override
  late int _x;

  void poe() {
    super._x = 1;
    _x = 2;
  }

  String le() => '${super._x} $_x';
}

// `super._a` of a field nobody overrides: the plain property.
class A {
  late int _a;
}

class B extends A {
  void poe() => super._a = 7;
  int le() => super._a + _a;
}

// Implementations of the same library: a getter and `noSuchMethod`.
class Fonte {
  late int _k;
  void poe(int v) => _k = v;
}

class FonteFalsa implements Fonte {
  @override
  int get _k => 21;
  @override
  set _k(int v) {}
  @override
  void poe(int v) {}
}

class Fantasma implements Fonte {
  @override
  dynamic noSuchMethod(Invocation i) => 5;
}

int leK(Fonte f) => f._k;

// `late:check` on the field wins over the library.
class Checada {
  @pragma('dart2js:late:check')
  late int _c;
  void poe() => _c = 3;
  int le() => _c;
}

// `late:check` on the class wins over the library.
@pragma('dart2js:late:check')
class ChecadaClasse {
  late final int _f;
  void poe(int v) => _f = v;
  int le() => _f;
}

// A mixin's field keeps its accessors.
mixin M {
  late int _m;
  void poeM(int v) => _m = v;
  int leM() => _m;
}

class ComM with M {}

// A public `late` field read from another object.
class Publico {
  late int valor;
  late final String nome;
}

int lePublico(Publico p) => p.valor;

String erro(Object? Function() f) {
  try {
    return '${f()}';
  } on Error {
    return 'LateError';
  }
}

List<String> roda() {
  final out = <String>[];
  final v = Vista()..cria('raiz');
  out.add(v.le());
  v.troca();
  out.add(v.le());
  out.add('inits $inits');

  final s = Sub()..poe(5);
  final b = Base()..poe(6);
  out.add('${s.le()} ${b.le()}');

  final f = Filho()..poe();
  out.add(f.le());

  final bb = B()..poe();
  out.add('${bb.le()}');

  final fonte = Fonte()..poe(4);
  out.add('${leK(fonte)} ${leK(FonteFalsa())} ${leK(Fantasma())}');

  final c = Checada();
  out.add(erro(() => c.le()));
  c.poe();
  out.add('${c.le()}');

  final cc = ChecadaClasse();
  out.add(erro(() => cc.le()));
  cc.poe(1);
  out.add('${cc.le()}');
  out.add(erro(() {
    cc.poe(2);
    return cc.le();
  }));

  final m = ComM()..poeM(8);
  out.add('${m.leM()}');

  final p = Publico()
    ..valor = 11
    ..nome = 'n';
  out.add('${lePublico(p)} ${p.nome}');
  return out;
}
