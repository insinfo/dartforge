// `==`, `!=` e `identical` com cada par de tipos estáticos dos dois lados: o `==` do JavaScript converte (`1 == '1'`, `0 == ''`, `1 == true`), o do Dart não.
enum Cor { azul, verde }

enum Outro { azul, verde }

// Os valores que o `==` do JavaScript confunde.
final List<Lado> valores = [
  Lado(null), Lado(0, iN: 0), Lado(1, iN: 1), Lado(-0.0, dN: -0.0), //
  Lado(1.5, dN: 1.5), Lado(double.nan, dN: double.nan),
  for (final s in [
    '', '0', '1', '1.5', 'NaN', 'true', 'false', 'null', 'undefined', ' ', //
    'Cor.azul', '[object Object]',
  ])
    Lado(s, sN: s),
  Lado(true, bN: true), Lado(false, bN: false), Lado(Cor.azul, eN: Cor.azul), //
  Lado(Cor.verde, eN: Cor.verde), Lado(Outro.azul, fN: Outro.azul),
];

/// O mesmo valor visto por cada tipo estático; o que não cabe no tipo fica com um valor fixo.
class Lado {
  Lado(this.oN, {this.iN, this.dN, this.sN, this.bN, this.eN, this.fN})
      : i = iN ?? 7,
        d = dN ?? 7.5,
        n = iN ?? dN ?? 7,
        nN = iN ?? dN,
        s = sN ?? 'x',
        b = bN ?? false,
        e = eN ?? Cor.verde,
        f = fN ?? Outro.verde,
        o = oN ?? 'nada',
        dy = oN;
  final int i;
  final int? iN;
  final double d;
  final double? dN;
  final num n;
  final num? nN;
  final String s;
  final String? sN;
  final bool b;
  final bool? bN;
  final Cor e;
  final Cor? eN;
  final Outro f;
  final Outro? fN;
  final Object o;
  final Object? oN;
  final dynamic dy;
}

/// As posições verdadeiras, uma letra cada.
String bits(List<bool> l) => [
      for (int i = 0; i < l.length; i++)
        if (l[i]) String.fromCharCode(97 + i)
    ].join();

String eq_i(int a, Lado r) => bits([
      a == r.i,
      a == r.iN,
      a == r.d,
      a == r.dN,
      a == r.n,
      a == r.nN,
      a == r.s,
      a == r.sN,
      a == r.b,
      a == r.bN,
      a == r.e,
      a == r.eN,
      a == r.f,
      a == r.fN,
      a == r.o,
      a == r.oN,
      a == r.dy
    ]);
String ne_i(int a, Lado r) => bits([
      a != r.i,
      a != r.iN,
      a != r.d,
      a != r.dN,
      a != r.n,
      a != r.nN,
      a != r.s,
      a != r.sN,
      a != r.b,
      a != r.bN,
      a != r.e,
      a != r.eN,
      a != r.f,
      a != r.fN,
      a != r.o,
      a != r.oN,
      a != r.dy
    ]);
String eq_iN(int? a, Lado r) => bits([
      a == r.i,
      a == r.iN,
      a == r.d,
      a == r.dN,
      a == r.n,
      a == r.nN,
      a == r.s,
      a == r.sN,
      a == r.b,
      a == r.bN,
      a == r.e,
      a == r.eN,
      a == r.f,
      a == r.fN,
      a == r.o,
      a == r.oN,
      a == r.dy
    ]);
String ne_iN(int? a, Lado r) => bits([
      a != r.i,
      a != r.iN,
      a != r.d,
      a != r.dN,
      a != r.n,
      a != r.nN,
      a != r.s,
      a != r.sN,
      a != r.b,
      a != r.bN,
      a != r.e,
      a != r.eN,
      a != r.f,
      a != r.fN,
      a != r.o,
      a != r.oN,
      a != r.dy
    ]);
String eq_d(double a, Lado r) => bits([
      a == r.i,
      a == r.iN,
      a == r.d,
      a == r.dN,
      a == r.n,
      a == r.nN,
      a == r.s,
      a == r.sN,
      a == r.b,
      a == r.bN,
      a == r.e,
      a == r.eN,
      a == r.f,
      a == r.fN,
      a == r.o,
      a == r.oN,
      a == r.dy
    ]);
String ne_d(double a, Lado r) => bits([
      a != r.i,
      a != r.iN,
      a != r.d,
      a != r.dN,
      a != r.n,
      a != r.nN,
      a != r.s,
      a != r.sN,
      a != r.b,
      a != r.bN,
      a != r.e,
      a != r.eN,
      a != r.f,
      a != r.fN,
      a != r.o,
      a != r.oN,
      a != r.dy
    ]);
String eq_dN(double? a, Lado r) => bits([
      a == r.i,
      a == r.iN,
      a == r.d,
      a == r.dN,
      a == r.n,
      a == r.nN,
      a == r.s,
      a == r.sN,
      a == r.b,
      a == r.bN,
      a == r.e,
      a == r.eN,
      a == r.f,
      a == r.fN,
      a == r.o,
      a == r.oN,
      a == r.dy
    ]);
String ne_dN(double? a, Lado r) => bits([
      a != r.i,
      a != r.iN,
      a != r.d,
      a != r.dN,
      a != r.n,
      a != r.nN,
      a != r.s,
      a != r.sN,
      a != r.b,
      a != r.bN,
      a != r.e,
      a != r.eN,
      a != r.f,
      a != r.fN,
      a != r.o,
      a != r.oN,
      a != r.dy
    ]);
String eq_n(num a, Lado r) => bits([
      a == r.i,
      a == r.iN,
      a == r.d,
      a == r.dN,
      a == r.n,
      a == r.nN,
      a == r.s,
      a == r.sN,
      a == r.b,
      a == r.bN,
      a == r.e,
      a == r.eN,
      a == r.f,
      a == r.fN,
      a == r.o,
      a == r.oN,
      a == r.dy
    ]);
String ne_n(num a, Lado r) => bits([
      a != r.i,
      a != r.iN,
      a != r.d,
      a != r.dN,
      a != r.n,
      a != r.nN,
      a != r.s,
      a != r.sN,
      a != r.b,
      a != r.bN,
      a != r.e,
      a != r.eN,
      a != r.f,
      a != r.fN,
      a != r.o,
      a != r.oN,
      a != r.dy
    ]);
String eq_nN(num? a, Lado r) => bits([
      a == r.i,
      a == r.iN,
      a == r.d,
      a == r.dN,
      a == r.n,
      a == r.nN,
      a == r.s,
      a == r.sN,
      a == r.b,
      a == r.bN,
      a == r.e,
      a == r.eN,
      a == r.f,
      a == r.fN,
      a == r.o,
      a == r.oN,
      a == r.dy
    ]);
String ne_nN(num? a, Lado r) => bits([
      a != r.i,
      a != r.iN,
      a != r.d,
      a != r.dN,
      a != r.n,
      a != r.nN,
      a != r.s,
      a != r.sN,
      a != r.b,
      a != r.bN,
      a != r.e,
      a != r.eN,
      a != r.f,
      a != r.fN,
      a != r.o,
      a != r.oN,
      a != r.dy
    ]);
String eq_s(String a, Lado r) => bits([
      a == r.i,
      a == r.iN,
      a == r.d,
      a == r.dN,
      a == r.n,
      a == r.nN,
      a == r.s,
      a == r.sN,
      a == r.b,
      a == r.bN,
      a == r.e,
      a == r.eN,
      a == r.f,
      a == r.fN,
      a == r.o,
      a == r.oN,
      a == r.dy
    ]);
String ne_s(String a, Lado r) => bits([
      a != r.i,
      a != r.iN,
      a != r.d,
      a != r.dN,
      a != r.n,
      a != r.nN,
      a != r.s,
      a != r.sN,
      a != r.b,
      a != r.bN,
      a != r.e,
      a != r.eN,
      a != r.f,
      a != r.fN,
      a != r.o,
      a != r.oN,
      a != r.dy
    ]);
String eq_sN(String? a, Lado r) => bits([
      a == r.i,
      a == r.iN,
      a == r.d,
      a == r.dN,
      a == r.n,
      a == r.nN,
      a == r.s,
      a == r.sN,
      a == r.b,
      a == r.bN,
      a == r.e,
      a == r.eN,
      a == r.f,
      a == r.fN,
      a == r.o,
      a == r.oN,
      a == r.dy
    ]);
String ne_sN(String? a, Lado r) => bits([
      a != r.i,
      a != r.iN,
      a != r.d,
      a != r.dN,
      a != r.n,
      a != r.nN,
      a != r.s,
      a != r.sN,
      a != r.b,
      a != r.bN,
      a != r.e,
      a != r.eN,
      a != r.f,
      a != r.fN,
      a != r.o,
      a != r.oN,
      a != r.dy
    ]);
String eq_b(bool a, Lado r) => bits([
      a == r.i,
      a == r.iN,
      a == r.d,
      a == r.dN,
      a == r.n,
      a == r.nN,
      a == r.s,
      a == r.sN,
      a == r.b,
      a == r.bN,
      a == r.e,
      a == r.eN,
      a == r.f,
      a == r.fN,
      a == r.o,
      a == r.oN,
      a == r.dy
    ]);
String ne_b(bool a, Lado r) => bits([
      a != r.i,
      a != r.iN,
      a != r.d,
      a != r.dN,
      a != r.n,
      a != r.nN,
      a != r.s,
      a != r.sN,
      a != r.b,
      a != r.bN,
      a != r.e,
      a != r.eN,
      a != r.f,
      a != r.fN,
      a != r.o,
      a != r.oN,
      a != r.dy
    ]);
String eq_bN(bool? a, Lado r) => bits([
      a == r.i,
      a == r.iN,
      a == r.d,
      a == r.dN,
      a == r.n,
      a == r.nN,
      a == r.s,
      a == r.sN,
      a == r.b,
      a == r.bN,
      a == r.e,
      a == r.eN,
      a == r.f,
      a == r.fN,
      a == r.o,
      a == r.oN,
      a == r.dy
    ]);
String ne_bN(bool? a, Lado r) => bits([
      a != r.i,
      a != r.iN,
      a != r.d,
      a != r.dN,
      a != r.n,
      a != r.nN,
      a != r.s,
      a != r.sN,
      a != r.b,
      a != r.bN,
      a != r.e,
      a != r.eN,
      a != r.f,
      a != r.fN,
      a != r.o,
      a != r.oN,
      a != r.dy
    ]);
String eq_e(Cor a, Lado r) => bits([
      a == r.i,
      a == r.iN,
      a == r.d,
      a == r.dN,
      a == r.n,
      a == r.nN,
      a == r.s,
      a == r.sN,
      a == r.b,
      a == r.bN,
      a == r.e,
      a == r.eN,
      a == r.f,
      a == r.fN,
      a == r.o,
      a == r.oN,
      a == r.dy
    ]);
String ne_e(Cor a, Lado r) => bits([
      a != r.i,
      a != r.iN,
      a != r.d,
      a != r.dN,
      a != r.n,
      a != r.nN,
      a != r.s,
      a != r.sN,
      a != r.b,
      a != r.bN,
      a != r.e,
      a != r.eN,
      a != r.f,
      a != r.fN,
      a != r.o,
      a != r.oN,
      a != r.dy
    ]);
String eq_eN(Cor? a, Lado r) => bits([
      a == r.i,
      a == r.iN,
      a == r.d,
      a == r.dN,
      a == r.n,
      a == r.nN,
      a == r.s,
      a == r.sN,
      a == r.b,
      a == r.bN,
      a == r.e,
      a == r.eN,
      a == r.f,
      a == r.fN,
      a == r.o,
      a == r.oN,
      a == r.dy
    ]);
String ne_eN(Cor? a, Lado r) => bits([
      a != r.i,
      a != r.iN,
      a != r.d,
      a != r.dN,
      a != r.n,
      a != r.nN,
      a != r.s,
      a != r.sN,
      a != r.b,
      a != r.bN,
      a != r.e,
      a != r.eN,
      a != r.f,
      a != r.fN,
      a != r.o,
      a != r.oN,
      a != r.dy
    ]);
String eq_f(Outro a, Lado r) => bits([
      a == r.i,
      a == r.iN,
      a == r.d,
      a == r.dN,
      a == r.n,
      a == r.nN,
      a == r.s,
      a == r.sN,
      a == r.b,
      a == r.bN,
      a == r.e,
      a == r.eN,
      a == r.f,
      a == r.fN,
      a == r.o,
      a == r.oN,
      a == r.dy
    ]);
String ne_f(Outro a, Lado r) => bits([
      a != r.i,
      a != r.iN,
      a != r.d,
      a != r.dN,
      a != r.n,
      a != r.nN,
      a != r.s,
      a != r.sN,
      a != r.b,
      a != r.bN,
      a != r.e,
      a != r.eN,
      a != r.f,
      a != r.fN,
      a != r.o,
      a != r.oN,
      a != r.dy
    ]);
String eq_fN(Outro? a, Lado r) => bits([
      a == r.i,
      a == r.iN,
      a == r.d,
      a == r.dN,
      a == r.n,
      a == r.nN,
      a == r.s,
      a == r.sN,
      a == r.b,
      a == r.bN,
      a == r.e,
      a == r.eN,
      a == r.f,
      a == r.fN,
      a == r.o,
      a == r.oN,
      a == r.dy
    ]);
String ne_fN(Outro? a, Lado r) => bits([
      a != r.i,
      a != r.iN,
      a != r.d,
      a != r.dN,
      a != r.n,
      a != r.nN,
      a != r.s,
      a != r.sN,
      a != r.b,
      a != r.bN,
      a != r.e,
      a != r.eN,
      a != r.f,
      a != r.fN,
      a != r.o,
      a != r.oN,
      a != r.dy
    ]);
String eq_o(Object a, Lado r) => bits([
      a == r.i,
      a == r.iN,
      a == r.d,
      a == r.dN,
      a == r.n,
      a == r.nN,
      a == r.s,
      a == r.sN,
      a == r.b,
      a == r.bN,
      a == r.e,
      a == r.eN,
      a == r.f,
      a == r.fN,
      a == r.o,
      a == r.oN,
      a == r.dy
    ]);
String ne_o(Object a, Lado r) => bits([
      a != r.i,
      a != r.iN,
      a != r.d,
      a != r.dN,
      a != r.n,
      a != r.nN,
      a != r.s,
      a != r.sN,
      a != r.b,
      a != r.bN,
      a != r.e,
      a != r.eN,
      a != r.f,
      a != r.fN,
      a != r.o,
      a != r.oN,
      a != r.dy
    ]);
String eq_oN(Object? a, Lado r) => bits([
      a == r.i,
      a == r.iN,
      a == r.d,
      a == r.dN,
      a == r.n,
      a == r.nN,
      a == r.s,
      a == r.sN,
      a == r.b,
      a == r.bN,
      a == r.e,
      a == r.eN,
      a == r.f,
      a == r.fN,
      a == r.o,
      a == r.oN,
      a == r.dy
    ]);
String ne_oN(Object? a, Lado r) => bits([
      a != r.i,
      a != r.iN,
      a != r.d,
      a != r.dN,
      a != r.n,
      a != r.nN,
      a != r.s,
      a != r.sN,
      a != r.b,
      a != r.bN,
      a != r.e,
      a != r.eN,
      a != r.f,
      a != r.fN,
      a != r.o,
      a != r.oN,
      a != r.dy
    ]);
String eq_dy(dynamic a, Lado r) => bits([
      a == r.i,
      a == r.iN,
      a == r.d,
      a == r.dN,
      a == r.n,
      a == r.nN,
      a == r.s,
      a == r.sN,
      a == r.b,
      a == r.bN,
      a == r.e,
      a == r.eN,
      a == r.f,
      a == r.fN,
      a == r.o,
      a == r.oN,
      a == r.dy
    ]);
String ne_dy(dynamic a, Lado r) => bits([
      a != r.i,
      a != r.iN,
      a != r.d,
      a != r.dN,
      a != r.n,
      a != r.nN,
      a != r.s,
      a != r.sN,
      a != r.b,
      a != r.bN,
      a != r.e,
      a != r.eN,
      a != r.f,
      a != r.fN,
      a != r.o,
      a != r.oN,
      a != r.dy
    ]);

/// `!=` é o contrário de `==` em cada posição.
String trocados(String eq, String ne) => [
      for (int i = 0; i < 17; i++)
        if (eq.contains(String.fromCharCode(97 + i)) == ne.contains(String.fromCharCode(97 + i)))
          '$i'
    ].join(',');
String id_oN(Object? a, Lado r) => bits([
      identical(a, r.i),
      identical(a, r.iN),
      identical(a, r.d),
      identical(a, r.dN),
      identical(a, r.n),
      identical(a, r.nN),
      identical(a, r.s),
      identical(a, r.sN),
      identical(a, r.b),
      identical(a, r.bN),
      identical(a, r.e),
      identical(a, r.eN),
      identical(a, r.f),
      identical(a, r.fN),
      identical(a, r.o),
      identical(a, r.oN),
      identical(a, r.dy)
    ]);
String id_nN(num? a, Lado r) => bits([
      identical(a, r.i),
      identical(a, r.iN),
      identical(a, r.d),
      identical(a, r.dN),
      identical(a, r.n),
      identical(a, r.nN),
      identical(a, r.s),
      identical(a, r.sN),
      identical(a, r.b),
      identical(a, r.bN),
      identical(a, r.e),
      identical(a, r.eN),
      identical(a, r.f),
      identical(a, r.fN),
      identical(a, r.o),
      identical(a, r.oN),
      identical(a, r.dy)
    ]);

// Variáveis de tipo: sem limite, com limite e com limite anulável.
String deT<T>(T a, Lado r) => bits([
      a == r.i,
      a == r.iN,
      a == r.d,
      a == r.dN,
      a == r.n,
      a == r.nN,
      a == r.s,
      a == r.sN,
      a == r.b,
      a == r.bN,
      a == r.e,
      a == r.eN,
      a == r.f,
      a == r.fN,
      a == r.o,
      a == r.oN,
      a == r.dy
    ]);
String deTN<T extends Object>(T? a, Lado r) => bits([
      a == r.i,
      a == r.iN,
      a == r.d,
      a == r.dN,
      a == r.n,
      a == r.nN,
      a == r.s,
      a == r.sN,
      a == r.b,
      a == r.bN,
      a == r.e,
      a == r.eN,
      a == r.f,
      a == r.fN,
      a == r.o,
      a == r.oN,
      a == r.dy
    ]);
String deNum<T extends num>(T a, T? b, Lado r) => bits([
      a == r.i,
      a == r.iN,
      a == r.d,
      a == r.dN,
      a == r.n,
      a == r.nN,
      a == r.s,
      a == r.sN,
      a == r.b,
      a == r.bN,
      a == r.e,
      a == r.eN,
      a == r.f,
      a == r.fN,
      a == r.o,
      a == r.oN,
      a == r.dy,
      b == r.i,
      b == r.iN,
      b == r.d,
      b == r.dN,
      b == r.n,
      b == r.nN,
      b == r.s,
      b == r.sN,
      b == r.b,
      b == r.bN,
      b == r.e,
      b == r.eN,
      b == r.f,
      b == r.fN,
      b == r.o,
      b == r.oN,
      b == r.dy,
      a == b,
      b == a
    ]);
String deNumN<T extends num?>(T a, Lado r) => bits([
      a == r.i,
      a == r.iN,
      a == r.d,
      a == r.dN,
      a == r.n,
      a == r.nN,
      a == r.s,
      a == r.sN,
      a == r.b,
      a == r.bN,
      a == r.e,
      a == r.eN,
      a == r.f,
      a == r.fN,
      a == r.o,
      a == r.oN,
      a == r.dy
    ]);
String deTexto<T extends String?>(T a, Lado r) => bits([
      a == r.i,
      a == r.iN,
      a == r.d,
      a == r.dN,
      a == r.n,
      a == r.nN,
      a == r.s,
      a == r.sN,
      a == r.b,
      a == r.bN,
      a == r.e,
      a == r.eN,
      a == r.f,
      a == r.fN,
      a == r.o,
      a == r.oN,
      a == r.dy
    ]);
bool mesmoT<T>(T a, T b) => a == b;
bool doisT<S, T>(S a, T b) => a == b;
bool doisNum<S extends num?, T extends String?>(S a, T b) => a == b;

// `switch` e padrões de constante.
String porInt(int? v) {
  switch (v) {
    case 0:
      return 'zero';
    case 1:
      return 'um';
    case null:
      return 'nulo';
    default:
      return '-';
  }
}

String porTexto(String? v) {
  switch (v) {
    case '':
      return 'vazio';
    case '1':
      return 'um';
    case null:
      return 'nulo';
  }
  return '-';
}

String porDinamico(dynamic v) {
  switch (v) {
    case 0:
      return 'zero';
    case 1:
      return 'um';
    case '1':
      return 'texto um';
    case '':
      return 'vazio';
    case true:
      return 'verdadeiro';
    case false:
      return 'falso';
    case Cor.azul:
      return 'azul';
    case 'Cor.azul':
      return 'texto azul';
    case null:
      return 'nulo';
    default:
      return '-';
  }
}

String porObjeto(Object? v) => switch (v) {
      0 => 'zero',
      '0' => 'texto zero',
      1 || true => 'um ou verdadeiro',
      '' => 'vazio',
      == false => 'falso',
      Cor.azul => 'azul',
      null => 'nulo',
      _ => '-',
    };

String seCaso(num? n, dynamic d) {
  final r = <String>[];
  if (n case 1) r.add('n1');
  if (n case == 0) r.add('n0');
  if (n case != 1) r.add('n!1');
  if (d case 1) r.add('d1');
  if (d case '1') r.add('dt1');
  if ([d] case [1]) r.add('l1');
  if ({'k': d} case {'k': ''}) r.add('mv');
  return r.join(' ');
}

// Buscas em listas que só podem ser um array.
class Listas {
  final List<int?> inteiros = [1, null, 0];
  final List<Object?> tudo = [1, '1', null, '', false, 1.5, Cor.azul];
  final List<dynamic> dinamica = [0, '0', true];
  final List<num> numeros = [1, 1.5, -0.0];
  final List<String> textos = ['1', '', 'true'];

  String busca(Object? v, int? i, num? n, String? s) => [
        inteiros.contains(v), inteiros.indexOf(i), //
        tudo.contains(v), tudo.indexOf(v), tudo.lastIndexOf(v),
        dinamica.contains(v), dinamica.indexOf(v),
        numeros.contains(v), numeros.indexOf(n ?? 9),
        textos.contains(v), textos.indexOf(s ?? 'z'),
      ]
          .map((x) => x == true
              ? 'S'
              : x == false
                  ? 'N'
                  : '$x')
          .join(' ');
}

// Nulos de origens diferentes: campo nunca escrito, parâmetro omitido, mapa sem a chave.
class Vazio {
  int? n;
  String? s;
  bool? b;
  Cor? e;
  Object? o;
  dynamic d;
}

String nulos(Map<String, int> m, [int? p, dynamic q]) {
  final v = Vazio();
  int? local;
  return bits([
    v.n == p, v.n == q, v.n == local, v.n == m['x'], p == m['x'], //
    v.s == q, v.b == q, v.e == q, v.o == v.n, v.d == v.s, v.n == v.d,
    identical(v.n, m['x']), identical(p, v.o), identical(q, v.d), v.o == v.d,
    v.n != p, v.d != v.n, v.n == null, m['x'] == null, q == null, null == v.d,
  ]);
}

// Um operador do programa: só é chamado com os dois lados não nulos.
class Igual {
  int chamadas = 0;
  @override
  bool operator ==(Object other) {
    chamadas++;
    return true;
  }

  @override
  int get hashCode => 1;
}

void main() {
  for (final a in valores) {
    final v = a.oN;
    print('$v');
    void linha(String nome, String Function(Lado r) f) {
      final partes = [
        for (int i = 0; i < valores.length; i++)
          if (f(valores[i]) case final p when p != '') '$i$p'
      ];
      print('  $nome ${partes.join(' ')}');
    }

    linha('i', (r) => eq_i(a.i, r));
    linha('i!', (r) => trocados(eq_i(a.i, r), ne_i(a.i, r)));
    linha('iN', (r) => eq_iN(a.iN, r));
    linha('iN!', (r) => trocados(eq_iN(a.iN, r), ne_iN(a.iN, r)));
    linha('d', (r) => eq_d(a.d, r));
    linha('d!', (r) => trocados(eq_d(a.d, r), ne_d(a.d, r)));
    linha('dN', (r) => eq_dN(a.dN, r));
    linha('dN!', (r) => trocados(eq_dN(a.dN, r), ne_dN(a.dN, r)));
    linha('n', (r) => eq_n(a.n, r));
    linha('n!', (r) => trocados(eq_n(a.n, r), ne_n(a.n, r)));
    linha('nN', (r) => eq_nN(a.nN, r));
    linha('nN!', (r) => trocados(eq_nN(a.nN, r), ne_nN(a.nN, r)));
    linha('s', (r) => eq_s(a.s, r));
    linha('s!', (r) => trocados(eq_s(a.s, r), ne_s(a.s, r)));
    linha('sN', (r) => eq_sN(a.sN, r));
    linha('sN!', (r) => trocados(eq_sN(a.sN, r), ne_sN(a.sN, r)));
    linha('b', (r) => eq_b(a.b, r));
    linha('b!', (r) => trocados(eq_b(a.b, r), ne_b(a.b, r)));
    linha('bN', (r) => eq_bN(a.bN, r));
    linha('bN!', (r) => trocados(eq_bN(a.bN, r), ne_bN(a.bN, r)));
    linha('e', (r) => eq_e(a.e, r));
    linha('e!', (r) => trocados(eq_e(a.e, r), ne_e(a.e, r)));
    linha('eN', (r) => eq_eN(a.eN, r));
    linha('eN!', (r) => trocados(eq_eN(a.eN, r), ne_eN(a.eN, r)));
    linha('f', (r) => eq_f(a.f, r));
    linha('f!', (r) => trocados(eq_f(a.f, r), ne_f(a.f, r)));
    linha('fN', (r) => eq_fN(a.fN, r));
    linha('fN!', (r) => trocados(eq_fN(a.fN, r), ne_fN(a.fN, r)));
    linha('o', (r) => eq_o(a.o, r));
    linha('o!', (r) => trocados(eq_o(a.o, r), ne_o(a.o, r)));
    linha('oN', (r) => eq_oN(a.oN, r));
    linha('oN!', (r) => trocados(eq_oN(a.oN, r), ne_oN(a.oN, r)));
    linha('dy', (r) => eq_dy(a.dy, r));
    linha('dy!', (r) => trocados(eq_dy(a.dy, r), ne_dy(a.dy, r)));
    // Zeros e NaN: `identical` é diferente na web.
    if (a.dN == null) {
      linha('id', (r) => r.dN == 0 ? '' : id_oN(v, r));
      linha('idn', (r) => r.dN == 0 ? '' : id_nN(a.nN, r));
    }
    linha('T', (r) => deT(a.oN, r));
    linha('T int', (r) => deT(a.iN, r));
    linha('T txt', (r) => deT(a.s, r));
    linha('T?', (r) => deTN(a.oN, r));
    linha('T num', (r) => deNum(a.n, a.nN, r));
    linha('T int', (r) => deNum<int>(a.i, a.iN, r));
    linha('T num?', (r) => deNumN(a.nN, r));
    linha('T txt?', (r) => deTexto(a.sN, r));
    linha(
        'TT',
        (r) => bits([
              mesmoT(a.oN, r.oN),
              mesmoT(a.nN, r.nN),
              doisT(a.nN, r.sN),
              doisT(a.iN, r.dy),
              doisNum(a.nN, r.sN)
            ]));
    print('  ${porInt(a.iN)} ${porTexto(a.sN)} ${porDinamico(v)} ${porObjeto(v)}');
    print('  ${seCaso(a.nN, v)} | ${Listas().busca(v, a.iN, a.nN, a.sN)}');
  }
  print(nulos({}));
  final x = Igual();
  Object? nada;
  dynamic d = 1;
  Igual? y = x;
  print([x == 1, x == nada, nada == x, d == x, y == x, y == d, x != d]);
  print(x.chamadas);
}
