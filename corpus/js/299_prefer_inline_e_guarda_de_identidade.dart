// Funções de topo com `@pragma('dart2js:prefer-inline')` (e
// `vm:prefer-inline`) escritas no lugar da chamada, e a guarda de identidade
// (`a === b || f(a, b)`) de uma função que começa por
// `if (identical(a, b)) return …;`. Os argumentos são avaliados uma vez, na
// ordem, mesmo com efeitos; NaN, 0.0 contra -0.0 e null seguem as respostas
// da VM; um `if` que o mundo prova falso some do corpo. Um campo de `this`
// passado como argumento é lido no lugar, mas não depois de uma chamada que
// pode mudá-lo (nem uma variável local que um closure muda).

const bool modoDev = bool.fromEnvironment('modo.dev');
bool conferindo = false;
final log = <String>[];

@pragma('dart2js:prefer-inline')
bool quaseIdentico(Object? a, Object? b) {
  if (identical(a, b)) return true;
  if (a is String && b is String) return a == b;
  if (a is num && b is num) return a == b || (a.isNaN && b.isNaN);
  if (a is Function || a is Record) return a == b;
  return false;
}

@pragma('vm:prefer-inline')
bool mudou(Object? antigo, Object? novo, [String? nome]) {
  if (quaseIdentico(antigo, novo)) return false;
  if (modoDev && conferindo) {
    log.add('conferindo $nome');
    return false;
  }
  return true;
}

@pragma('dart2js:prefer-inline')
bool diferente(Object? a, Object? b) {
  if (identical(a, b)) return false;
  return !quaseIdentico(a, b);
}

@pragma('dart2js:prefer-inline')
bool ambos(bool a, bool b) => a && b;

int contador = 0;
Object? proximo(Object? v) {
  contador++;
  log.add('arg $v');
  return v;
}

@pragma('dart2js:prefer-inline')
bool depoisDeMudar(Object? a, Object? b) {
  if (muda()) return false;
  return quaseIdentico(a, b);
}

Caixa? atual;
void Function()? aoMudar;
bool muda() {
  atual?.campo = 99;
  aoMudar?.call();
  return false;
}

class Caixa {
  Object? campo = 1;
  bool teste(Object? v) => depoisDeMudar(campo, v);
  bool testeThis(Object? v) => depoisDeMudar(this.campo, v);
}

class Vinculo {
  Object? valor = Sentinela.instancia;
  int mudancas = 0;

  void atualiza(Object? v) {
    if (mudou(valor, v, 'valor')) {
      valor = v;
      mudancas++;
    }
  }
}

class Sentinela {
  static final instancia = Sentinela();
}

void main() {
  print([
    quaseIdentico(double.nan, double.nan),
    quaseIdentico(0.0, -0.0),
    quaseIdentico(-0.0, 0.0),
    quaseIdentico(null, null),
    quaseIdentico(null, 0),
    quaseIdentico('a' * 2, 'aa'),
    quaseIdentico(1, 1.0),
    quaseIdentico(<int>[], <int>[]),
    quaseIdentico((1, 2), (1, 2)),
    quaseIdentico(print, print),
  ]);
  print([
    mudou(double.nan, double.nan),
    mudou(0.0, -0.0),
    mudou(null, false),
    mudou('x', 'x', 'n'),
    diferente(1, 2),
    diferente(3, 3),
    diferente(double.nan, double.nan),
  ]);
  // Argumentos com efeitos: avaliados uma vez, na ordem.
  var i = 0;
  print(mudou(proximo(i++), proximo(i++)));
  print([i, contador, log]);
  var x = 1;
  print(quaseIdentico(x, x = 2));
  print(x);
  print(ambos(true, i > 1));

  final v = Vinculo();
  for (final n in [1, 1, 2, 2.0, double.nan, double.nan, null, null, 'a', 'a']) {
    v.atualiza(n);
  }
  print(v.mudancas);
  print(log.length);

  // O valor do campo e o da variável são os de antes da chamada de `muda`.
  final c = Caixa();
  atual = c;
  print([c.teste(1), c.campo, c.teste(99), c.testeThis(99)]);
  c.campo = 1;
  print(c.testeThis(1));
  var y = 1;
  aoMudar = () => y = 7;
  print([depoisDeMudar(y, 1), y]);
}
