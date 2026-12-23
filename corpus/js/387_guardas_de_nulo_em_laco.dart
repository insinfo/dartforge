// Uma cadeia com duas ou mais guardas de nulo (`a?.b?.c()`) dentro de um laço: quando a primeira dá nulo, a segunda não pode ler o valor que ela guardou na volta anterior.
class No {
  No(this.valor, [this.prox]);
  int valor;
  No? prox;
  No eu() => this;
  No? talvez(bool sim) => sim ? prox : null;
  void soma(int n) => valor += n;
  int operator [](int i) => valor + i;
  void operator []=(int i, int v) => valor = v + i;
  int Function(int)? get funcao => prox == null ? null : (x) => x + valor;
}

int? guardado;
final registro = <String>[];

No? visto(No? n, String nome) {
  registro.add(nome);
  return n;
}

void leituras(No a) {
  for (var i = 2; i >= -1; i--) {
    final base = i >= 1 ? a : null;
    guardado = base?.prox?.eu().valor;
    print([
      guardado,
      base?.prox?.valor,
      base?.prox?.prox?.eu().valor,
      base?.eu().prox?.prox?.valor,
      base?.talvez(i == 2)?.prox?.valor.isEven,
      base?.prox?[i],
      base?.prox?.prox?[i].toString().length,
      base?.prox?.funcao?.call(1),
      base?.prox?.funcao?.call(1).isOdd,
    ].join(' '));
  }
}

void escritas(No a) {
  for (var i = 0; i < 4; i++) {
    final base = i.isEven ? a : null;
    base?.prox?.valor = i * 10;
    base?.prox?.prox?.valor += i;
    base?.prox?.eu().valor++;
    base?.prox?[i] = 100;
    base?.prox?.soma(i + 1);
    base?.prox?.prox?.eu().soma(1);
    base?.prox
      ?..valor += 1
      ..soma(2);
    print('${a.valor} ${a.prox!.valor} ${a.prox!.prox!.valor}');
  }
}

void ordem(No a) {
  for (var i = 0; i < 3; i++) {
    final v = visto(i == 1 ? null : a, 'base$i')?.prox?.talvez(visto(a, 'arg$i') != null)?.valor;
    print('$v $registro');
    registro.clear();
  }
}

int soma(List<No?> nos) {
  var t = 0;
  for (final n in nos) {
    t += n?.prox?.eu().valor ?? 1;
    if (n?.prox?.eu().valor case final v?) t += v * 100;
  }
  return t;
}

String recursiva(No? n, int fundo) {
  final r = StringBuffer();
  while (fundo-- > 0) {
    r.write(n?.prox?.eu().valor);
    r.write(',');
    r.write(recursiva(fundo.isEven ? n?.prox : null, fundo));
  }
  return r.toString();
}

void primeira() {
  final a = No(1, No(2, No(3)));
  leituras(a);
  escritas(a);
  ordem(a);
  print(soma([a, null, a.prox, null, No(9), a, null]));
  print(recursiva(a, 4));
  final f = [for (var i = 0; i < 3; i++) (i == 1 ? null : a)?.prox?.eu().valor];
  print(f);
}

// Todas as formas de leitura e escrita guardadas, com o registro de quais operandos foram avaliados.
class N {
  N(this.v, [this.p]);
  int v;
  int? talvez;
  N? p;
  dynamic d;
  N eu() => this;
  int operator [](int i) => v + i;
  void operator []=(int i, int x) => v = x + i;
  int? Function(int)? f;
  String toString() => 'N$v';
}

extension type Et(N n) {
  int get dobro => n.v * 2;
  set dobro(int x) => n.v = x ~/ 2;
  Et? get prox => n.p == null ? null : Et(n.p!);
  int operator [](int i) => n.v + i;
  void operator []=(int i, int x) => n.v = x - i;
  int soma(int k) => n.v + k;
}

extension Ex on N {
  int get tri => v * 3;
  set tri(int x) => v = x ~/ 3;
  N? get ep => p;
  int mais(int k) => v + k;
}

final log = <String>[];
T ver<T>(T x, String n) {
  log.add(n);
  return x;
}

void mostra(String n, Object? r, N a) {
  print('$n: $r | ${a.v} ${a.p!.v} ${a.p!.p!.v} | ${a.p!.talvez} | $log');
  log.clear();
}

N novo() => N(1, N(2, N(3)..f = ((x) => x)));

void formas() {
  for (var i = 3; i >= 0; i--) {
    final a = novo();
    final b = i.isOdd ? a : null;
    mostra('tres', ver(b, 'b')?.p?.p?.f?.call(ver(i, 'i')), a);
    mostra('w3', ver(b, 'b')?.p?.p?.v = ver(i, 'i'), a);
    mostra('w3+', ver(b, 'b')?.p?.p?.v += ver(i, 'i'), a);
    mostra('w3++', ver(b, 'b')?.p?.p?.v++, a);
    mostra('--w3', --ver(b, 'b')?.p?.p?.v, a);
    mostra('w2 na', ver(b, 'b')?.p?.talvez ??= ver(i, 'i'), a);
    mostra('w2 na2', ver(b, 'b')?.p?.talvez ??= ver(i + 1, 'i'), a);
    mostra('idx', ver(b, 'b')?.p?[ver(i, 'i')] = ver(7, 'v'), a);
    mostra('idx+', ver(b, 'b')?.p?.p?[ver(i, 'i')] += ver(7, 'v'), a);
    mostra('idx++', ver(b, 'b')?.p?.p?[ver(i, 'i')]++, a);
    mostra('casc', ver(b, 'b')?.p?.p?..v = ver(i, 'i')..v += ver(1, 'j'), a);
    mostra('casc2', ver<N?>(b?.p?.eu(), 'b')?..v = ver(b?.p?.p?.v ?? 9, 'i')..p?.v += 3, a);
    mostra('ifnull', b?.p?.p?.f?.call(i) ?? b?.p?.eu().v ?? ver(-1, 'n'), a);
    mostra('arg', ver(b?.p?.eu().v, '${b?.p?.p?.v}'), a);
    a.p!.talvez = b?.p?.p?.v;
    mostra('setter', null, a);
    a.v = (b?.p?.p?.v = i) ?? -4;
    mostra('valor', null, a);
    mostra('bang', b?.p?.p!.v, a);
    mostra('interp', 'x${b?.p?.p}y${b?.p?.eu().v}', a);
    mostra('meio', b?.p?.eu().p!.v += 5, a);
    mostra('meio2', b?.p?.eu().p![1] += 5, a);
    mostra('ex', b?.p?.p?.tri, a);
    mostra('exw', b?.p?.p?.tri = ver(30, 'v'), a);
    mostra('exw+', b?.p?.p?.tri += ver(3, 'v'), a);
    mostra('exm', b?.p?.ep?.mais(ver(1, 'v')), a);
    mostra('exn', b?.p?.eu().ep!.tri -= 3, a);
    final Et? t = b == null ? null : Et(b);
    mostra('et', t?.prox?.prox?.dobro, a);
    mostra('etw', t?.prox?.prox?.dobro = ver(44, 'v'), a);
    mostra('etw+', t?.prox?.prox?.dobro += ver(2, 'v'), a);
    mostra('etw++', t?.prox?.prox?.dobro++, a);
    mostra('eti', t?.prox?.prox?[ver(1, 'i')], a);
    mostra('etiw', t?.prox?.prox?[ver(1, 'i')] = ver(8, 'v'), a);
    mostra('etiw+', t?.prox?.prox?[ver(1, 'i')] += ver(8, 'v'), a);
    mostra('etm', t?.prox?.prox?.soma(ver(1, 'i')), a);
    mostra('etn', t?.prox!.dobro += 6, a);
    mostra('etn2', t?.prox![2] += 6, a);
    mostra('etn3', t?.prox!.dobro = 6, a);
    dynamic d = b;
    mostra('dyn', d?.p?.p?.v, a);
    mostra('dynw', d?.p?.p?.v = ver(5, 'v'), a);
    mostra('dynw+', d?.p?.p?.v += ver(5, 'v'), a);
    mostra('dyni', d?.p?.p?[ver(1, 'i')], a);
    mostra('dyniw', d?.p?.p?[ver(1, 'i')] = ver(2, 'v'), a);
    mostra('dyniw+', d?.p?.p?[ver(1, 'i')] += ver(2, 'v'), a);
    mostra('dync', d?.p?.eu()?.p?.eu().v, a);
    mostra('lista', [b?.p?.p?.v, ...?b?.p?.p?.f?.call(i)?.toString().codeUnits, if (b?.p?.p case final x?) x], a);
    mostra('cond', (b?.p?.p?.v ?? 0) > 1 ? b?.p?.eu() : a.p?.p?.eu().v, a);
    N x;
    (x = a).p?.p?.v = b?.p?.p?.v ?? 77;
    mostra('atrib', x, a);
    final fecho = () => b?.p?.p?.eu().v;
    mostra('fecho', fecho(), a);
    int? pares, impares;
    (pares, impares) = (b?.p?.p?.v, b?.p?.eu().v);
    mostra('pad', '$pares $impares', a);
    mostra('sw', switch (b?.p?.p?.v) { null => 'nulo', final int k => k + (b?.p?.p?.v ?? 0) }, a);
    mostra('throw', () { try { return b?.p?.p?.v ?? (throw 'nada'); } catch (e) { return e; } }(), a);
  }
}

// As mesmas formas com `await` e `yield`.
class Na {
  Na(this.v, [this.p]);
  int v;
  Na? p;
  Future<Na> eu() async => this;
  String toString() => "Na$v";
}

Future<T> verA<T>(T x, String n) async {
  log.add(n);
  return x;
}

void mostraA(String n, Object? r, Na a) {
  print('$n: $r | ${a.v} ${a.p!.v} ${a.p!.p!.v} | $log');
  log.clear();
}

Stream<int?> fluxo(Na a) async* {
  for (var i = 0; i < 4; i++) {
    final b = i.isEven ? a : null;
    yield b?.p?.p?.v;
    yield b?.p?.p?.v = i;
    yield (await b?.p?.eu())?.p?.v;
  }
}

Iterable<int?> itera(Na a) sync* {
  for (var i = 0; i < 4; i++) {
    final b = i.isEven ? a : null;
    yield b?.p?.p?.v;
    yield b?.p?.p?.v += i;
  }
}

Future<void> assincronas() async {
  for (var i = 3; i >= 0; i--) {
    final a = Na(1, Na(2, Na(3)));
    final b = i.isOdd ? a : null;
    mostraA('w', b?.p?.p?.v = await verA(i, 'i'), a);
    mostraA('w+', b?.p?.p?.v += await verA(i, 'i'), a);
    mostraA('r', (await verA(b, 'b'))?.p?.p?.v, a);
    mostraA('rc', await (await verA(b, 'b'))?.p?.eu(), a) ;
    mostraA('casc', b?.p?.p?..v = await verA(8, 'i')..v += 1, a);
    mostraA('n', b?.p?.p?.v ?? await verA(8, 'n'), a);
    mostraA('n2', await b?.p?.p?.eu() ?? await verA(8, 'n'), a);
  }
  print(await fluxo(Na(1, Na(2, Na(3)))).toList());
  print(itera(Na(1, Na(2, Na(3)))).toList());
}

Future<void> main() async {
  primeira();
  formas();
  await assincronas();
}
