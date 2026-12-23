// Um campo privado de tipo `Object?` só guarda o que os lugares que o escrevem guardam: o compilador usa isso para decidir `is`, `==` e `identical`. Cada classe tem uma forma de escrita que muda a resposta.
import 'dart:async';

const Object vazio = _Vazio();
const Object apelido = vazio;

class _Vazio {
  const _Vazio();
}

@pragma('dart2js:prefer-inline')
bool igual(Object? a, Object? b) {
  if (identical(a, b)) return true;
  if (a is String && b is String) return a == b;
  if (a is num && b is num) return a == b || (a.isNaN && b.isNaN);
  if (a is Function || a is Stream || a is Record) return a == b;
  return false;
}

String tipo(Object? v) => [
      if (v == null) 'nulo',
      if (v is String) 'texto',
      if (v is num) 'numero',
      if (v is bool) 'bool',
      if (v is Function) 'funcao',
      if (v is List) 'lista',
      if (v is Record) 'registro',
      if (v is _Vazio) 'vazio',
      if (v is Pai) 'pai',
    ].join('+');

/// Só textos, como a ligação de um modelo.
class SoTexto {
  Object? _v = apelido;
  int trocas = 0;
  void poe(String s) {
    if (!igual(_v, s)) {
      _v = s;
      trocas++;
    }
  }

  String diz() => '${tipo(_v)} ${_v is String} ${_v is num} ${_v == null} ${identical(_v, vazio)} $trocas';
}

/// Sem valor inicial, e um texto que pode ser nulo.
class SemInicio {
  Object? _v;
  void poe(String? s) => _v = s;
  String diz() => '${tipo(_v)} ${_v == null} ${_v ?? 'padrão'} ${_v is String}';
}

class PorDynamic {
  Object? _d = 'x';
  void poe(String s) => _d = s;
  void troca(dynamic outro, dynamic v) => outro._d = v;
  String diz() => '${tipo(_d)} ${_d is String} ${_d is num} ${igual(_d, 7)}';
}

/// O mesmo nome noutra classe não muda a primeira, mas a escrita dinâmica alcança as duas.
class PorDynamicTambem {
  Object? _d = 1;
  String diz() => '${tipo(_d)} ${_d is int}';
}

class PeloConstrutor {
  Object? _c;
  PeloConstrutor(this._c);
  PeloConstrutor.lista(Object? v) : _c = v;
  void poe(String s) => _c = s;
  String diz() => '${tipo(_c)} ${_c is bool} ${igual(_c, true)}';
}

class PeloFor {
  Object? _f = '';
  Object? _g = '';
  void roda() {
    for (_f in <Object?>[1, true]) {}
    final l = [for (_g in <Object?>['a', null]) 1];
    print(l.length);
  }

  String diz() => '${tipo(_f)} ${_f is String} ${tipo(_g)} ${_g is String} ${_g == null}';
}

class PorConta {
  dynamic _n = 1;
  dynamic _s = 'a';
  void roda() {
    _n++;
    _n += 0.5;
    _s += 'b';
    _s ??= 3;
  }

  String diz() => '${tipo(_n)} ${_n is String} ${_n > 2} ${tipo(_s)} $_s';
}

/// A escrita pela classe de cima alcança o campo de mesmo nome da de baixo.
class Pai {
  Object? _p = 'pai';
  void poe(Object? v) => _p = v;
  String diz() => '${tipo(_p)} ${_p is String}';
}

class Filho extends Pai {
  Object? _p = 'filho';
  String dizFilho() => '${tipo(_p)} ${_p is String} ${tipo(super._p)}';
}

class PorSuper extends Pai {
  void poeSuper(int v) => super._p = v;
}

/// Um valor que é função, registro, lista ou fluxo.
class Outros {
  Object? _a = 0;
  Object? _r = 0;
  Object? _l = 0;
  Object? _s = 0;
  int soma(int x) => x + 1;
  void poe() {
    _a = soma;
    _r = (1, 'a');
    _l = <int>[];
    _s = Stream<int>.empty();
  }

  String diz() => [
        tipo(_a), igual(_a, soma), tipo(_r), igual(_r, (1, 'a')), tipo(_l), igual(_l, <int>[]), //
        _s is Stream, igual(_s, 0),
      ].join(' ');
}

/// O tipo do valor guardado é o de uma variável de tipo.
class Generica<T> {
  Object? _t;
  void poe(T v) => _t = v;
  String diz() => '${tipo(_t)} ${_t is T} ${_t is num}';
}

class PorCascata {
  Object? _q = 'q';
  Object? _w = 'w';
}

mixin Mistura {
  Object? _m = 'm';
  void poeMistura(int v) => _m = v;
  String dizMistura() => '${tipo(_m)} ${_m is String}';
}

class ComMistura with Mistura {}

class ComMistura2 extends ComMistura with Mistura {
  void outra() => _m = true;
}

/// O campo herdado de `Base` também é o de `Contrato`: quem escreve pelo contrato escreve nele, e as duas classes não são uma subtipo da outra.
class Contrato {
  Object? _k = 1.5;
}

class Base {
  Object? _k = 'base';
  String dizBase() => '${tipo(_k)} ${_k is String} ${_k is num} ${igual(_k, 3)}';
}

class Ambos extends Base implements Contrato {}

void pelaInterface(Contrato c, int v) => c._k = v;

/// `late`: nada escrito é um erro, não um valor.
class Tardio {
  late Object? _z;
  late Object? _y = igual(1, 1);
  Object? _x = 'x';
  String le() {
    try {
      return '${tipo(_z)} ${_z is String}';
    } catch (e) {
      return 'não escrito';
    }
  }

  String diz() => '${le()} ${tipo(_y)} ${tipo(_x)} ${_x is String}';
}

/// Um `enum` e uma classe com mixin também são objetos.
enum Cor { azul, verde }

mixin Marca {}

class Marcado with Marca {}

class DeEnum {
  Object? _e;
  Object? _u = Cor.verde;
  Object? _m = Marcado();
  String diz() => [
        _e is Cor, _u is Cor, _u is Object, _e is Enum, _u == Cor.verde, identical(_u, _e), _u is Marca, _e is String, //
        _m is Marca, _m is Marcado, _m is Cor, eCor(_e), eCor(_m), eMarca(_m), eMarca(_u),
      ].join(' ');
}

bool eCor(Object? o) => o is Cor;
bool eMarca(Object? o) => o is Marca;

void main() {
  final deEnum = DeEnum();
  print(deEnum.diz());
  deEnum._e = Cor.verde;
  print(deEnum.diz());
  final contrato = Contrato(), base = Base(), ambos = Ambos();
  print('${base.dizBase()} ${ambos.dizBase()} ${tipo(contrato._k)}');
  pelaInterface(contrato, 2);
  pelaInterface(ambos, 3);
  print('${base.dizBase()} ${ambos.dizBase()} ${tipo(contrato._k)}');
  final tardio = Tardio();
  print(tardio.diz());
  tardio
    .._z = 'z'
    .._y = null
    .._x = tardio._y;
  print(tardio.diz());

  final a = SoTexto();
  print(a.diz());
  a
    ..poe('')
    ..poe('')
    ..poe('b');
  print(a.diz());

  final b = SemInicio();
  print(b.diz());
  b.poe('z');
  print(b.diz());
  b.poe(null);
  print(b.diz());

  final c = PorDynamic(), c2 = PorDynamicTambem();
  print('${c.diz()} ${c2.diz()}');
  c.troca(c, 7);
  c.troca(c2, 'sete');
  print('${c.diz()} ${c2.diz()}');

  for (final v in [true, 'a', null, 1.5]) {
    print('${PeloConstrutor(v).diz()} ${(PeloConstrutor.lista(v)..poe('s')).diz()} ${PeloConstrutor.lista(v).diz()}');
  }

  final f = PeloFor();
  print(f.diz());
  f.roda();
  print(f.diz());

  final n = PorConta();
  print(n.diz());
  n.roda();
  print(n.diz());

  final p = Pai(), q = Filho(), s = PorSuper();
  print('${p.diz()} ${q.diz()} ${q.dizFilho()} ${s.diz()}');
  for (final Pai x in [p, q, s]) {
    x.poe(3);
  }
  print('${p.diz()} ${q.diz()} ${q.dizFilho()} ${s.diz()}');
  s.poeSuper(4);
  q.poe('de novo');
  print('${q.diz()} ${q.dizFilho()} ${s.diz()}');

  final o = Outros();
  print(o.diz());
  o.poe();
  print(o.diz());

  final g = Generica<int>(), h = Generica<String?>();
  print('${g.diz()} ${h.diz()}');
  g.poe(1);
  h.poe('h');
  print('${g.diz()} ${h.diz()}');

  final r = PorCascata()
    .._q = 1
    .._w ??= 2;
  PorCascata? talvez = r;
  print('${tipo(r._q)} ${r._q is String} ${tipo(r._w)}');
  talvez?._w = false;
  print('${tipo(r._w)} ${r._w is String} ${r._w is bool}');

  final m = ComMistura(), m2 = ComMistura2();
  print('${m.dizMistura()} ${m2.dizMistura()}');
  m.poeMistura(1);
  m2.outra();
  print('${m.dizMistura()} ${m2.dizMistura()}');
}
