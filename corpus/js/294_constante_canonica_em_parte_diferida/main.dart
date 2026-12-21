// Uma constante canônica criada no código de uma biblioteca diferida é o mesmo
// objeto que a constante igual criada pelo código inicial: `identical` continua
// verdadeiro quando a biblioteca vira uma parte separada do arquivo de produção.
import 'parte.dart' deferred as parte;

class Ponto {
  final int x, y;
  const Ponto(this.x, this.y);
}

const List<int> lista = [1, 2, 3];
const Map<String, int> mapa = {'a': 1};
const Set<String> conjunto = {'x', 'y'};
const Ponto origem = Ponto(0, 0);

Future<void> main() async {
  await parte.loadLibrary();
  print(identical(parte.lista(), lista));
  print(identical(parte.mapa(), mapa));
  print(identical(parte.conjunto(), conjunto));
  print(identical(parte.origem(), origem));
  print(identical(parte.listaDiferente(), lista));
  print(parte.lista());
}
