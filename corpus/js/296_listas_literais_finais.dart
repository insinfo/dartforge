// Listas que só podem ser vetores JavaScript, provadas pelo fluxo de
// valores: variável de topo, campo estático, campo de instância lido de
// `this` (também numa classe genérica e numa subclasse) e local, todos finais
// e inicializados por um literal não `const`. `length`, `isEmpty`,
// `isNotEmpty`, o índice, o `for`-in e `add` seguem as respostas da VM, com as
// checagens do argumento e dos limites; um literal com argumento de tipo sob
// um tipo declarado mais largo continua checando o elemento.

final List<String> livres = [];
final numeros = <int>[1, 2, 3];
final List<num> largos = <int>[];
final List<Object?> mistos = [null, 'a', ...numeros, if (numeros.length > 2) 9];

class Pool {
  static final List<int> guardados = [];
  final List<String> itens = [];
  final pares = [0];

  void guarda(String s) {
    itens.add(s);
    this.itens.add(s.toUpperCase());
    guardados.add(itens.length);
    Pool.guardados.add(this.itens.length);
  }

  String resumo() {
    final b = StringBuffer();
    for (final s in itens) {
      b.write(s);
    }
    return '${itens.length} ${itens.isEmpty} ${this.itens.isNotEmpty} '
        '${itens[0]} ${itens[itens.length - 1]} $b ${pares.length}';
  }
}

class Caixa<T> {
  final List<T> conteudo = [];

  void poe(T v) => conteudo.add(v);
  T primeiro() => conteudo[0];
  int get tamanho => conteudo.length;
}

class PoolFilho extends Pool {
  String total() {
    itens.add('filho');
    return '${itens.length} ${pares[0]}';
  }
}

String erro(void Function() f) {
  try {
    f();
    return 'sem erro';
  } on RangeError {
    return 'RangeError';
  } on TypeError {
    return 'TypeError';
  } on UnsupportedError {
    return 'UnsupportedError';
  }
}

void main() {
  print('${livres.length} ${livres.isEmpty} ${livres.isNotEmpty}');
  livres.add('x');
  livres.add('y');
  print('${livres.length} ${livres.isEmpty} ${livres.isNotEmpty} ${livres[1]}');
  print(livres.removeLast());
  print(livres);

  var soma = 0;
  for (final n in numeros) {
    soma += n;
  }
  numeros.add(4);
  print('$soma ${numeros.length} ${numeros[3]} $numeros');
  print(erro(() => numeros[10]));
  print(erro(() => numeros[-1]));
  print(erro(() => livres[5]));

  print(erro(() => largos.add(1.5)));
  largos.add(2);
  print('$largos ${largos.length}');

  dynamic d = 'texto';
  print(erro(() => numeros.add(d)));
  d = 7;
  numeros.add(d);
  print(numeros);

  print('$mistos ${mistos.length} ${mistos[0]} ${mistos[5]}');
  mistos.add(1.5);
  print(mistos.length);

  final p = Pool();
  p.guarda('a');
  p.guarda('b');
  print(p.resumo());
  print(Pool.guardados);

  final c = Caixa<int>();
  c.poe(3);
  c.poe(4);
  print('${c.primeiro()} ${c.tamanho} ${c.conteudo}');
  print(erro(() => (c as Caixa<dynamic>).poe('não')));

  final f = PoolFilho();
  f.guarda('z');
  print(f.total());

  final locais = <String>[];
  final List<int> declarados = [];
  for (var i = 0; i < 3; i++) {
    locais.add('l$i');
    declarados.add(i * 2);
  }
  print('${locais.length} ${locais[2]} ${locais.isNotEmpty} $declarados');
  final captura = () => locais.add('fecho');
  captura();
  print('${locais.length} ${locais.last}');
  var texto = '';
  for (final s in locais) {
    texto += s;
  }
  print(texto);
  final List<num> estreito = <int>[];
  print(erro(() => estreito.add(0.5)));
  print(estreito.isEmpty);
}
