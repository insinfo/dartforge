// A library under `@pragma('dart2js:late:trust')`, as the generated views
// are. Its private `late` fields without an initializer become plain
// properties that every generative constructor of the declaring class sets
// to `undefined` first. Each case would break if that store came after a
// write (the value would be lost), reached another class's field, or ran in
// a class that does not declare the field. Every read happens after a write,
// except under `late:check`, where the read must throw.
@pragma('dart2js:late:trust')
library;

final log = <String>[];

// The super constructor calls a method the subclass overrides, which writes
// the subclass's field before the subclass's body runs: the store of
// `undefined` must not come after it.
class Base {
  late int _b;
  Base() {
    _b = 1;
    inicia();
  }
  void inicia() {}
  int get b => _b;
}

class EscreveNoSuper extends Base {
  late final int _y;
  late String? _s;
  EscreveNoSuper() : super() {
    log.add('corpo $_y $_s $b');
  }
  @override
  void inicia() {
    _y = 5;
    _s = null;
  }
}

// The super constructor calls an overridden method that reads a field the
// subclass's initializer list wrote before `super()`.
class LeNoSuper {
  LeNoSuper() {
    log.add('super le ${le()}');
  }
  int le() => 0;
}

class IniciaNaLista extends LeNoSuper {
  late final int _z;
  IniciaNaLista(int z)
      : _z = z * 2,
        super();
  @override
  int le() => _z;
}

// A closure made in the constructor reads the field after it is written.
class Fecho {
  late int _n;
  late final int Function() ler;
  Fecho(int n) {
    ler = () => _n;
    _n = n;
  }
  void mais() => _n++;
}

// Initializing formal, super parameter, redirecting and factory constructors,
// and a generic class (its constructor sets `$ti` first).
class Formal {
  late final int _f;
  late int _g;
  Formal(this._f) {
    _g = _f + 1;
  }
  Formal.nomeado() : this(40);
  factory Formal.fabrica(int v) => Formal(v * 10);
  String get texto => '$_f $_g';
}

class SuperParam extends Formal {
  late String _h;
  SuperParam(super._f) {
    _h = 'h$texto';
  }
  String get h => _h;
}

class Caixa<T> {
  late T _v;
  late final List<T> _l;
  Caixa(T v) {
    _v = v;
    _l = [v, v];
  }
  String get texto => '$_v ${_l.length} ${_l is List<T>}';
}

// A field of the same name in a subclass of the same library: the subclass
// field overrides the base one, so both keep their accessors.
class Pai {
  late int _r;
  void poePai(int v) => _r = v;
  int lePai() => _r;
}

class Redeclara extends Pai {
  @override
  late int _r;
  void poeFilho(int v) => _r = v;
  int leFilho() => _r;
  void poeSuper(int v) => super._r = v;
  int leSuper() => super._r;
}

// A `mixin class` used as a mixin: its field is copied into each
// application and keeps its accessors.
mixin class Misturada {
  late int _m;
  void poeM(int v) => _m = v;
  int get m => _m;
}

class ComMistura extends Base with Misturada {}

// A base class of the library whose private field has the same name as a
// private field of a subclass in another library: two different members.
class BaseOutra {
  late int _p;
  void poeBase(int v) => _p = v;
  int leBase() => _p;
}

// `late:check` on the class wins over the library: the read before the write
// and the second write of a `late final` still throw.
@pragma('dart2js:late:check')
class Checada {
  late int _c;
  late final int _d;
  void poe(int v) => _c = v;
  int le() => _c;
  void poeD(int v) => _d = v;
  int leD() => _d;
}

String erro(Object? Function() f) {
  try {
    return '${f()}';
  } on Error catch (e) {
    return e.runtimeType.toString().contains('Late') ? 'LateError' : 'Error';
  }
}

List<String> roda() {
  final out = <String>[];
  final e = EscreveNoSuper();
  out.addAll(log);
  log.clear();
  out.add('${e._y} ${e._s} ${e.b}');

  final i = IniciaNaLista(21);
  out.addAll(log);
  log.clear();
  out.add('${i._z}');

  final f = Fecho(3);
  f.mais();
  out.add('${f.ler()}');

  out.add(Formal(1).texto);
  out.add(Formal.nomeado().texto);
  out.add(Formal.fabrica(2).texto);
  out.add(SuperParam(7).h);
  out.add(Caixa<String>('s').texto);
  out.add(Caixa<int>(4).texto);

  final r = Redeclara()
    ..poePai(1)
    ..poeSuper(3)
    ..poeFilho(2);
  out.add('${r.lePai()} ${r.leFilho()} ${r.leSuper()}');

  final m = ComMistura()..poeM(9);
  out.add('${m.m} ${m.b}');

  final c = Checada();
  out.add(erro(() => c.le()));
  c.poe(3);
  out.add('${c.le()}');
  out.add(erro(() => c.leD()));
  c.poeD(1);
  out.add(erro(() {
    c.poeD(2);
    return c.leD();
  }));
  out.add('${c.leD()}');
  return out;
}
