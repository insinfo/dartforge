// diverge-ddc: `dart:js_interop` só existe na web; na VM o programa nem compila.
// Um valor `undefined` que vem do JavaScript é `null` para o Dart: nenhuma comparação decidida pelo compilador pode separar os dois.
import 'dart:js_interop';

@JS('nuncaDefinido')
external JSAny? get _nada;
@JS('nuncaDefinido')
external int? get _nadaInt;
@JS('nuncaDefinido')
external String? get _nadaTexto;

Object? qualquer() => _nada;
int? inteiro() => _nadaInt;
String? texto() => _nadaTexto;

class C {
  Object? _v;
  Object? _w = 'w';
  int? n = 3;
  String? s = 's';
  C? prox;
  void poe() {
    _v = _nada;
    _w = _nadaTexto;
    n = _nadaInt;
    s = _nadaTexto;
  }

  String diz(C? outro) => [
        _v == null, _v == _w, identical(_v, null), identical(_v, prox), identical(_w, _v), //
        n == null, n == outro?.n, s == outro?.s, identical(n, outro?.n), n == inteiro(), //
        _v ?? 'padrão', _w ?? 'padrão', n ?? -1, s?.length ?? -2, _w is String, _v is Null, '$_v $n $s',
      ].join(' ');
}

bool mesmo(Object? a, Object? b) => identical(a, b);
bool igual(int? a, int? b) => a == b;
bool igualTexto(String? a, String? b) => a == b;
bool igualObjeto(C? a, C? b) => a == b;

String laco(int? inicio, Object? o) {
  var n = inicio, voltas = 0;
  while (n == null || n < 3) {
    n = n == null ? 0 : n + 1;
    if (identical(o, null)) voltas++;
  }
  return '$n $voltas';
}

int? soma(int? a, int? b) => a == null ? b : (b == null ? a : a + b);

void main() {
  final c = C(), d = C();
  print(c.diz(d));
  c.poe();
  print(c.diz(d));
  print(c.diz(null));
  d.poe();
  print(c.diz(d));
  print('${mesmo(qualquer(), null)} ${mesmo(null, qualquer())} ${mesmo(qualquer(), qualquer())} ${mesmo(qualquer(), 0)}');
  print('${igual(inteiro(), null)} ${igual(null, inteiro())} ${igual(inteiro(), 0)} ${igualTexto(texto(), null)} ${igualTexto('', texto())}');
  print('${igualObjeto(null, c.prox)} ${igualObjeto(c, null)}');
  print('${laco(inteiro(), qualquer())} ${laco(null, qualquer())} ${laco(1, 1)}');
  print('${soma(inteiro(), 2)} ${soma(2, inteiro())} ${soma(inteiro(), null)} ${soma(null, inteiro()) == null}');
  print('${switch (inteiro()) { null => 'nulo', _ => 'algo' }} ${qualquer().runtimeType == Null} ${<Object?>{null, qualquer()}.length}');
}
