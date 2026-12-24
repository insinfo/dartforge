// `const [...]` de literais pelo grafo: identidade entre funções e voltas, tipo do elemento, imutabilidade e o contexto que decide se o literal é constante.
class No {
  final List<List<Object?>> filhos = [];
  void atributos(int n, List<String> a) => filhos.add([n, a]);
  void valores(List<Object?> a) => filhos.add(a);
}

void cria(No n, bool b) {
  n.atributos(1, const ['class', 'x', 'id', 'y']);
  if (b) {
    n.atributos(2, const ['class', 'x', 'id', 'y']);
  } else {
    n.atributos(3, const <String>[]);
  }
  n.valores(const [1, 2.5, true, null, 'a\'b\n']);
}

List<Object> tipos() {
  const List<num> a = [1, 2];
  return [const [1, 2], const <num>[1, 2], const <Object>[1, 2], a];
}

bool igualEmVoltas(int n) {
  List<int>? antes;
  for (var i = 0; i < n; i++) {
    final atual = const [7, 8];
    if (antes != null && !identical(antes, atual)) return false;
    antes = atual;
  }
  return antes != null;
}

/// Sem `const` a cada chamada há uma lista nova, que pode mudar.
List<int> nova(int x) {
  final l = [7, 8];
  l.add(x);
  return l;
}

String muda(List<int> l) {
  try {
    l.add(1);
    return 'mudou';
  } on UnsupportedError {
    return 'imutável';
  }
}

String chama(int x) => muda(x > 0 ? const [7, 8] : nova(x));

double soma(List<double> l, int i) => l[i] + l.length;
double comInteiros(int i) => soma(const [1, 2, 3.5], i);

void main() {
  final n = No();
  cria(n, true);
  cria(n, false);
  print(n.filhos);
  print(identical(n.filhos[0][1], n.filhos[1][1]));
  print(identical(n.filhos[2], n.filhos[5]));
  final t = tipos();
  print([for (final x in t) '${x is List<int>} ${x is List<num>}']);
  print([for (final x in t) identical(x, t[1])]);
  print(igualEmVoltas(4));
  print('${nova(1)} ${nova(2)} ${identical(nova(1), nova(1))}');
  print('${chama(1)} ${chama(0)}');
  print('${comInteiros(0) == 4} ${comInteiros(2)}');
}
