// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// `null` do Dart e `undefined` do JavaScript são o mesmo valor em `==`, `!=`, `identical`, `switch`, padrões, `??` e buscas em listas, com qualquer tipo estático.
import 'dart:js_interop';

@JS('JSON.parse')
external Obj parse(String s);

extension type Obj._(JSObject _) implements JSObject {
  external int? get i;
  external double? get d;
  external num? get n;
  external String? get s;
  external bool? get b;
  external JSAny? get o;
}

class Campos {
  int? i;
  double? d;
  num? n;
  String? s;
  bool? b;
  Object? o;
  dynamic dy;
  void le(Obj v) {
    i = v.i;
    d = v.d;
    n = v.n;
    s = v.s;
    b = v.b;
    o = v.o;
    dy = v.o;
  }
}

String bits(List<bool> l) => l.map((v) => v ? '1' : '0').join();

String pares(Campos a, Campos b) => [
      bits([a.i == b.i, a.i == b.d, a.i == b.n, a.i == b.s, a.i == b.b, a.i == b.o, a.i == b.dy]),
      bits([a.n == b.i, a.n == b.d, a.n == b.n, a.n == b.s, a.n == b.b, a.n == b.o, a.n == b.dy]),
      bits([a.s == b.i, a.s == b.d, a.s == b.n, a.s == b.s, a.s == b.b, a.s == b.o, a.s == b.dy]),
      bits([a.b == b.i, a.b == b.d, a.b == b.n, a.b == b.s, a.b == b.b, a.b == b.o, a.b == b.dy]),
      bits([a.o == b.i, a.o == b.d, a.o == b.n, a.o == b.s, a.o == b.b, a.o == b.o, a.o == b.dy]),
      bits([a.dy == b.i, a.dy == b.d, a.dy == b.n, a.dy == b.s, a.dy == b.b, a.dy == b.o]),
      bits([a.i != b.i, a.s != b.s, a.b != b.b, a.o != b.o, a.dy != b.dy, a.i != b.dy]),
      bits([identical(a.i, b.i), identical(a.s, b.s), identical(a.o, b.dy), identical(a.n, b.s)]),
      bits([
        t(a.i, b.i),
        t<Object?>(a.i, b.s),
        tn(a.i, b.i),
        tn(a.d, b.d),
        ts(a.s, b.s),
        tu(a.i, b.s)
      ]),
    ].join(' ');

bool t<T>(T a, T b) => a == b;
bool tn<T extends num?>(T a, T b) => a == b;
bool ts<T extends String?>(T a, T b) => a == b;
bool tu<A, B>(A a, B b) => a == b;

const int? nada = null;

String escolhe(int? v) {
  switch (v) {
    case 1:
      return 'um';
    case null:
      return 'nulo';
    default:
      return 'outro';
  }
}

String escolheNome(int? v) {
  switch (v) {
    case 1:
      return 'um';
    case nada:
      return 'nulo';
  }
  return 'outro';
}

String escolheTexto(String? v) {
  switch (v) {
    case 'a':
    case null:
      return 'a ou nulo';
  }
  return 'outro';
}

String escolheBool(bool? v) => switch (v) {
      true => 'sim',
      false => 'não',
      null => 'nulo',
    };

String repete(int? v) {
  final r = <String>[];
  switch (v) {
    inicio:
    case null:
      r.add('nulo');
      break;
    case 1:
      r.add('um');
      continue inicio;
  }
  return r.join('>');
}

class Listas {
  final List<int?> i = [1, null];
  final List<Object?> o = [];
  String busca(Campos c) {
    o.add('x');
    o.add(c.o);
    return '${i.contains(c.i)} ${i.indexOf(c.i)} ${o.contains(null)} ${o.indexOf(null)} ${o.contains(c.s)}';
  }
}

String padrao(Campos c) => [
      c.i ?? 'n', c.s ?? 'n', c.b ?? 'n', c.o ?? 'n', c.dy ?? 'n', //
      c.i == null, null == c.s, c.o != null, c.dy == null,
      if (c.i case null) 'case',
      if (c.dy case null) 'case',
      if (c.o case == null) 'case',
      {c.o: 1}[null], <Object?, int>{null: 2}[c.s],
    ].join(' ');

void main() {
  final novo = Campos();
  final fora = Campos()..le(parse('{}'));
  final nulo = Campos()..le(parse('{"i": null, "s": null, "o": null}'));
  final cheio = Campos()..le(parse('{"i": 1, "d": 1.5, "n": 1, "s": "1", "b": true, "o": 1}'));
  for (final a in [novo, fora, nulo, cheio]) {
    for (final b in [novo, fora, nulo, cheio]) {
      print(pares(a, b));
    }
    print(
        '${escolhe(a.i)} ${escolheNome(a.i)} ${escolheTexto(a.s)} ${escolheBool(a.b)} ${repete(a.i)}');
    print(Listas().busca(a));
    print(padrao(a));
  }
}
