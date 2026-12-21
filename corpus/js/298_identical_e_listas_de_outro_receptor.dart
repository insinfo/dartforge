// `identical` com um lado não anulável e listas finais lidas de outro
// receptor. `identical(a, b)` com um dos lados de tipo não anulável compara
// direto, e o lado anulável pode chegar `null`. Um campo final inicializado
// por literal de lista, lido de um receptor cuja classe e as de baixo só
// alcançam essa declaração, é um vetor; uma classe que implementa a interface
// com outra lista, ou uma subclasse que sobrescreve o campo, não é provada e
// segue a lista dela (que pode ser imutável).

class No {
  final int id;
  No(this.id);
}

class Ponto {
  final int x;
  const Ponto(this.x);
}

class Recipiente {
  final List<No> nos = [];
}

class Fixo implements Recipiente {
  @override
  final List<No> nos = List.unmodifiable([No(7)]);
}

class Base {
  final List<int> valores = [1, 2];
}

class Derivada extends Base {
  @override
  List<int> get valores => const [9];
}

class Folha {
  final List<String> nomes = [];
}

int soma(Recipiente r) {
  var t = 0;
  for (var i = 0; i < r.nos.length; i++) {
    t += r.nos[i].id;
  }
  return t;
}

String tenta(Recipiente r) {
  try {
    r.nos.add(No(1));
    return 'ok ${r.nos.length}';
  } on UnsupportedError {
    return 'imutável ${r.nos.length}';
  }
}

String le(Base b) => '${b.valores.length} ${b.valores[0]} ${b.valores.isEmpty}';

String poe(Base b) {
  try {
    b.valores.add(3);
    return 'ok ${b.valores.length}';
  } on UnsupportedError {
    return 'imutável ${b.valores.length}';
  }
}

bool mesmo(No a, No? b) => identical(a, b);
bool mesmoAnulavel(No? a, No b) => identical(a, b);
bool mesmoInt(int a, Object? b) => identical(a, b);

void main() {
  final a = No(1), b = No(2);
  print([mesmo(a, a), mesmo(a, b), mesmo(a, null)]);
  print([mesmoAnulavel(null, a), mesmoAnulavel(b, b), mesmoAnulavel(a, b)]);
  print([mesmoInt(3, 3), mesmoInt(3, 4), mesmoInt(3, null), mesmoInt(3, '3')]);
  print([identical(true, 1 > 0), identical(false, 1 > 0)]);
  print([identical(const Ponto(1), const Ponto(1)), identical(Ponto(1), Ponto(1))]);
  final nada = <No?>[null].first;
  print(identical(a, nada));

  final r = Recipiente();
  r.nos.add(a);
  r.nos.add(b);
  print([soma(r), r.nos.length, r.nos.isEmpty, r.nos.isNotEmpty, r.nos[1].id]);
  print(tenta(r));
  final f = Fixo();
  print([soma(f), tenta(f)]);
  final lista = <Recipiente>[r, f];
  print(lista.map(soma).toList());
  try {
    print(r.nos[5].id);
  } on RangeError {
    print('fora');
  }

  print([le(Base()), le(Derivada())]);
  print([poe(Base()), poe(Derivada())]);
  final folha = Folha();
  folha.nomes.add('x');
  for (final n in folha.nomes) {
    print('nome $n ${folha.nomes.length}');
  }
}
