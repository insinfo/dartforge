// `catch`, `rethrow` e `for`-`in` pelo grafo: cláusulas por tipo, variáveis e campos escritos antes da exceção, saídas por `return`, `break` e `continue`, e as três formas de percorrer (array, outra lista, iterador do Dart).
import 'dart:collection';
import 'dart:typed_data';

final List<String> log = [];
T say<T>(String s, T v) {
  log.add(s);
  return v;
}

class Erro {
  Erro(this.n);
  final int n;
}

class Filho extends Erro {
  Filho() : super(9);
}

class Caixa {
  int v = 0;
  String s = '';
  int falha(int x) {
    v = x;
    if (x > 2) throw Filho();
    if (x > 1) throw Erro(x);
    if (x == 1) throw 'texto';
    if (x < 0) throw StateError('neg');
    return x;
  }
}

String clausulas(Caixa c, int x) {
  try {
    c.falha(x);
    return 'ok';
  } on Filho catch (e) {
    return 'Filho ${e.n} ${c.v}';
  } on Erro catch (e, st) {
    return 'Erro ${e.n} ${c.v} ${st is StackTrace}';
  } on String {
    return 'String ${c.v}';
  } catch (e) {
    return 'outro ${e is StateError}';
  }
}

int semClausula(Caixa c, int x) {
  try {
    return c.falha(x);
  } on Filho {
    c.v += 100;
  }
  return c.v;
}

int deNovo(Caixa c, int x) {
  try {
    try {
      return c.falha(x);
    } catch (e) {
      c.v += 10;
      if (e is String) rethrow;
      try {
        throw 'dentro';
      } catch (_) {
        c.v += 100;
        rethrow;
      }
    } finally {
      c.v += 1000;
    }
  } on String catch (s) {
    c.s = s;
  }
  return c.v;
}

// O campo e a variável valem o que tinham quando o corpo parou.
int parou(Caixa c, int x) {
  int n = 1;
  c.v = 5;
  try {
    n = 2;
    c.v = 6;
    if (x > 0) throw c;
    n = 3;
    c.v = 7;
  } catch (e) {
    n = n * 10 + c.v;
  }
  return n * 100 + c.v;
}

int emLaco(Caixa c) {
  int total = 0;
  fora:
  for (int i = -1; i < 5; i++) {
    try {
      total += c.falha(i);
      if (i == 0) continue;
    } on StateError {
      total += 1;
      continue fora;
    } on Erro catch (e) {
      total += e.n * 10;
      if (e is Filho) break fora;
    } catch (e) {
      total += 1000;
    } finally {
      total += 10000;
    }
    total += 100000;
  }
  return total;
}

class Passos implements Iterator<int> {
  Passos(this.resta);
  int resta;
  @override
  int get current => say('current$resta', resta);
  @override
  bool moveNext() => say('moveNext', --resta > 0);
}

class Conta extends Iterable<int> {
  Conta(this.n);
  final int n;
  @override
  Iterator<int> get iterator => say('iterator', Passos(n));
}

class Propria extends ListBase<int> {
  final List<int> dentro = [7, 8];
  @override
  int get length => say('length', dentro.length);
  @override
  set length(int v) => dentro.length = v;
  @override
  int operator [](int i) => say('[$i]', dentro[i]);
  @override
  void operator []=(int i, int v) => dentro[i] = v;
}

final List<int> fixa = [1, 2, 3, 4];

int soma(Iterable<int> l) {
  int t = 0;
  for (final x in l) {
    t = t * 10 + x;
  }
  return t;
}

int somaLista(List<int> l, int pula, int para) {
  int t = 0;
  for (int x in l) {
    if (x == pula) continue;
    if (x == para) break;
    x += 1;
    t = t * 10 + x;
  }
  return t;
}

int somaFixa() {
  int t = 0;
  for (final x in fixa) {
    for (final y in fixa) {
      if (y == x) break;
      t += x * y;
    }
  }
  return t;
}

int cresce() {
  int n = 0;
  final l = Caixas();
  for (final x in l.itens) {
    n += x;
  }
  return n;
}

class Caixas {
  final List<int> itens = [1, 2];
}

int semUsar(Iterable<int> l) {
  int n = 0;
  for (final _ in l) {
    n++;
  }
  return n;
}

int? primeiro(Iterable<int> l, int x) {
  for (final y in l) {
    if (y > x) return y;
  }
  return null;
}

int comTry(List<int> l, Caixa c) {
  int t = 0;
  for (final x in l) {
    try {
      t += c.falha(x);
    } on Erro catch (e) {
      t += e.n;
      if (e.n == 2) continue;
      t += 50;
    }
  }
  return t;
}

String tenta(Object? Function() f) {
  try {
    return '${f()}';
  } on Erro catch (e) {
    return 'Erro${e.n}';
  } catch (e) {
    return e is String ? e : '${e is StateError} ${e is TypeError}';
  }
}

void main() {
  final c = Caixa();
  for (int i = -1; i < 4; i++) {
    print([clausulas(c, i), tenta(() => semClausula(c, i)), tenta(() => deNovo(c, i)), c.v, c.s]);
  }
  print([parou(c, 0), parou(c, 1), emLaco(c), c.v]);
  print([soma([1, 2]), soma({3, 4}), soma(Uint8List.fromList([5, 6])), soma(const [])]);
  print([soma(Conta(3)), log]);
  log.clear();
  print([soma(Propria()), log]);
  log.clear();
  print([soma([1, 2, 3].map((x) => x * 2)), soma({'a': 1, 'b': 5}.values)]);
  print([somaLista([1, 2, 3, 4], 2, 4), somaLista(List.unmodifiable([5, 6]), 0, 0)]);
  print([somaFixa(), cresce(), semUsar([1, 1]), semUsar(Conta(3)), log]);
  print([primeiro([1, 5, 9], 4), primeiro(Conta(6), 4), primeiro(const [], 0)]);
  print([comTry([0, 2, 0], c), tenta(() => comTry([1], c)), comTry([3, 0], c)]);
}
