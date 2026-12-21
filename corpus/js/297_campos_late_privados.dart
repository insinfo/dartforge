// Campos `late` privados sem inicializador, lidos e escritos de `this`:
// `late final` escrito uma vez e lido muitas, a segunda escrita e a leitura
// antes da escrita com `LateError`, `null` guardado num `late` anulável, a
// segunda escrita depois de avaliar o valor, uma classe genérica, uma
// subclasse que lê o campo herdado, um fecho, uma escrita composta e um campo
// sobrescrito por getter e setter. A mensagem do erro não é comparada (a
// produção omite os nomes).

class No {
  late final String _rotulo;
  late int _contagem;
  late String? _nota;
  late final List<int> _itens;

  void cria(String r) {
    _rotulo = r;
    this._contagem = 0;
    _itens = [1, 2];
  }

  String le() => '$_rotulo ${this._rotulo.length} $_contagem ${_itens.length}';

  void soma() {
    _contagem = _contagem + 1;
    _contagem += 2;
    this._contagem++;
  }

  String nota() {
    _nota = null;
    final a = _nota == null;
    _nota = 'n';
    return '$a ${_nota!.length}';
  }

  String Function() fecho() => () => '$_rotulo/$_contagem';
}

class Filho extends No {
  String herdado() => '${_rotulo}!';
}

class Caixa<T> {
  late final T _valor;
  late T _ultimo;

  void poe(T v) {
    _valor = v;
    _ultimo = v;
  }

  void troca(T v) => _ultimo = v;
  String mostra() => '$_valor $_ultimo';
}

class Base {
  late String _nome;
  String nome() => _nome;
  void define(String n) => _nome = n;
}

class Sobrescreve extends Base {
  String get _nome => 'fixo';
  set _nome(String v) {}
}

var efeitos = 0;
String efeito(String s) {
  efeitos++;
  return s;
}

String erro(void Function() f) {
  try {
    f();
    return 'sem erro';
  } on TypeError {
    return 'TypeError';
  } on NoSuchMethodError {
    return 'NoSuchMethodError';
  } on Error {
    return 'LateError';
  }
}

void main() {
  final n = No();
  print(erro(() => n.le()));
  n.cria('raiz');
  print(n.le());
  n.soma();
  print(n.le());
  print(n.nota());
  print(n.fecho()());
  print(erro(() => n.cria('outra')));
  print(n.le());

  final m = No();
  m.cria('a');
  print(erro(() => m._rotulo = efeito('b')));
  print('$efeitos ${m._rotulo}');

  final f = Filho();
  print(erro(() => f.herdado()));
  f.cria('filho');
  print('${f.herdado()} ${f.le()}');

  final c = Caixa<int>();
  print(erro(() => c.mostra()));
  c.poe(3);
  c.troca(4);
  print(c.mostra());
  print(erro(() => c.poe(5)));

  final b = Base();
  print(erro(() => b.nome()));
  b.define('x');
  print(b.nome());
  final s = Sobrescreve();
  s.define('y');
  print(s.nome());
}
