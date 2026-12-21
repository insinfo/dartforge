// Campos de lista que só guardam listas literais novas ou `null` (lidos como
// arrays nativos), inclusive por um setter que repassa o parâmetro e depois
// de uma promoção; campos que também recebem outra lista (const,
// unmodifiable, por `dynamic`) mantêm o caminho geral, com os mesmos erros da
// VM. E a leitura rápida de campos `late` não anuláveis: inicializador
// preguiçoso, reatribuição, leitura antes de atribuir e uma implementação por
// `implements`.

class Dados {
  List<int>? itens;
  List<String> nomes = [];
  List<int>? outros;
  List<int>? dinamicos;
}

class Vista {
  final Dados _d = Dados();
  List<int>? get _itens => _d.itens;
  set _itens(List<int>? v) => _d.itens = v;

  void adiciona(int x) => (_itens ??= []).add(x);
  void limpa() => _itens = null;

  int soma() {
    final itens = _itens;
    var s = 0;
    if (itens != null) {
      for (var i = 0; i < itens.length; i++) {
        s += itens[i];
      }
    }
    return s;
  }

  int somaDireta() {
    final itens = _d.itens;
    if (itens == null) return -1;
    var s = 0;
    for (final x in itens) {
      s += x;
    }
    return s + itens.length;
  }
}

String tenta(void Function() f) {
  try {
    f();
    return 'ok';
  } on UnsupportedError {
    return 'UnsupportedError';
  } on RangeError {
    return 'RangeError';
  }
}

class Linha {
  Linha(this.id);
  final int id;
  late int dobro = id * 2;
  late String rotulo;
  late final int triplo = calcula();
  int chamadas = 0;
  int calcula() {
    chamadas++;
    return id * 3;
  }

  int le() => dobro + triplo + triplo;
}

class Falsa implements Linha {
  @override
  int get id => 7;
  @override
  int dobro = 70;
  @override
  String rotulo = 'falsa';
  @override
  int get triplo => 21;
  @override
  int chamadas = 0;
  @override
  int calcula() => 0;
  @override
  int le() => dobro + triplo;
}

// Um `late` que pode guardar `null` (T = int?) e inicializadores com efeito:
// cada um roda uma vez só.
int efeitos = 0;
int? efeito() {
  efeitos++;
  return null;
}

class Caixa<T> {
  late T x;
  late T y = efeito() as T;
  late int z = efeitos++ * 0 + 9;
  late final Object? w = efeito();
}

// Um mixin grava outra lista no campo: o campo fica no caminho geral.
class Base {
  List<int>? lista;
  void cria() => lista ??= [];
}

mixin Troca on Base {
  void troca() => lista = List.unmodifiable([1]);
}

class ComTroca extends Base with Troca {}

int leDobro(Linha l) => l.dobro;
String leRotulo(Linha l) => l.rotulo;

void main() {
  final v = Vista();
  print([v.soma(), v.somaDireta()]);
  for (var i = 1; i <= 4; i++) {
    v.adiciona(i);
  }
  print([v.soma(), v.somaDireta()]);
  v.limpa();
  print([v.soma(), v.somaDireta()]);

  final d = Dados();
  d.nomes.add('a');
  d.nomes = ['b', 'c'];
  d.nomes.add('d');
  print([d.nomes.length, d.nomes[0], d.nomes]);

  // `outros` recebe uma lista const e uma unmodifiable: o `add` falha.
  d.outros = const [1, 2];
  print(tenta(() => d.outros!.add(3)));
  d.outros = List.unmodifiable([4]);
  print(tenta(() => d.outros!.add(5)));
  print([d.outros!.length, d.outros![0]]);
  d.outros = [];
  print(tenta(() => d.outros![0]));

  // `dinamicos` recebe por `dynamic` uma lista de tamanho fixo.
  dynamic dd = d;
  dd.dinamicos = List<int>.filled(2, 0);
  print(tenta(() => d.dinamicos!.add(1)));
  print(d.dinamicos!.length);

  final l = Linha(5);
  print([l.dobro, l.le(), l.chamadas]);
  l.dobro = 1;
  print([l.dobro, leDobro(l), l.le(), l.chamadas]);
  try {
    print(l.rotulo);
  } on Error {
    print('erro late');
  }
  l.rotulo = 'r';
  print([l.rotulo, leRotulo(l)]);

  final c = Caixa<int?>();
  c.x = null;
  print([c.x, c.x, c.y, c.y, efeitos]);
  print([c.z, c.z, efeitos, c.w, c.w, efeitos]);
  final b = ComTroca();
  b.cria();
  b.lista!.add(2);
  print(b.lista);
  b.troca();
  print([tenta(() => b.lista!.add(3)), b.lista]);

  final f = Falsa();
  print([leDobro(f), leRotulo(f), f.le()]);
  final List<Linha> todas = [l, f, Linha(1)];
  print([for (final x in todas) leDobro(x) + x.triplo]);
}
