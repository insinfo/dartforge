// `x is C` quando nenhum objeto de `C` (nem de um subtipo) existe no programa:
// o teste é sempre falso, como o `dart2js` prova por inferência, e o ramo que ele
// protege some da produção. O valor testado continua sendo avaliado. Os testes
// de classes com instâncias, e `C?` com `null`, continuam valendo.
abstract interface class AoIniciar {
  void aoIniciar();
}

abstract interface class AoVerificar {
  void aoVerificar();
}

mixin Rastro {
  String rastro() => 'rastro';
}

class Caixa<T> {
  final T valor;
  Caixa(this.valor);
}

class Componente implements AoVerificar {
  int verificacoes = 0;
  @override
  void aoVerificar() => verificacoes++;
}

class NuncaCriado with Rastro implements AoIniciar {
  @override
  void aoIniciar() => print('nunca');
}

int chamadas = 0;
Object contado(Object o) {
  chamadas++;
  return o;
}

void ciclo(Object componente) {
  if (componente is AoIniciar) componente.aoIniciar();
  if (componente is AoVerificar) componente.aoVerificar();
  if (componente is! Rastro) print('sem rastro: ${componente.runtimeType}');
}

void main() {
  final c = Componente();
  for (var i = 0; i < 3; i++) {
    ciclo(c);
  }
  print(c.verificacoes);
  print(contado(c) is NuncaCriado);
  print(contado(c) is! AoIniciar);
  print(chamadas);
  Object? nada;
  print(nada is NuncaCriado?);
  print(nada is NuncaCriado);
  print(Caixa(1) is Caixa<String>);
  print(Caixa<Object>(c).valor is AoVerificar);
  print([c, 'texto', 3].where((e) => e is AoIniciar).length);
}
