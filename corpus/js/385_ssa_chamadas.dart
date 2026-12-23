// Chamadas pelo grafo: criação de objetos, valores de função, coleções do SDK, conversões, `throw` no meio de expressões e variáveis usadas num `try`.
import 'dart:collection';

final List<String> log = [];
T say<T>(String s, T v) {
  log.add(s);
  return v;
}

class Pair<A, B> {
  Pair(this.a, this.b);
  Pair.twice(A x, {required this.b}) : a = x;
  final A a;
  final B b;
  bool holds(Object? o) => o is A;
  A cast(Object? o) => o as A;
  Pair<B, A> flip() => Pair<B, A>(b, a);
}

class Base {
  Base(this.name) {
    log.add('new $name');
  }
  final String name;
}

class Derived extends Base {
  Derived(super.name, {this.extra = 3});
  final int extra;
}

class Shouting extends ListBase<int> {
  final List<int> inner = [1, 2, 3];
  @override
  int get length => say('length', inner.length);
  @override
  set length(int v) => inner.length = v;
  @override
  int operator [](int i) => say('get$i', inner[i]);
  @override
  void operator []=(int i, int v) {
    log.add('set$i');
    inner[i] = v;
  }

  @override
  void add(int v) {
    log.add('add$v');
    inner.add(v);
  }
}

class Holder {
  final List<int> own = [];
  final List<int> fixed = List<int>.filled(2, 0);
  int push(int v) {
    own.add(v);
    own.add(v + 1);
    return own.length;
  }

  int last() => own[own.length - 1];
  bool get isEmpty => own.isEmpty;
}

int first(List<int> l) => l[0] + l[0] + l.length;
void store(List<int> l, int i, int v) {
  l[i] = v;
  l.add(v);
}

int order(List<int> l) => l[say('i', 0)] + say('x', 1);
void orderSet(List<int> l) {
  l[say('i', 1)] = say('v', 9);
}

int look(Map<String, int> m, String k) => m[k] ?? -1;
void put(Map<String, int> m, String k) {
  m[k] = m.length + 1;
}

String text(String s, String t) =>
    '${s.contains(t)} ${s.startsWith(t)} ${s.endsWith(t)} ${s.indexOf(t)} ${s.lastIndexOf(t)}';
bool search(Object s, Pattern p) => s is String && s.contains(p);
int unit(String s) => s.codeUnitAt(1);
String cut(String s, int a, [int? b]) => s.substring(a, b) + s.toUpperCase();
bool among(List<Object?> l, Object? o) => l.contains(o);

int call0(int Function() f) => f() + f();
int call2(int Function(int, {int by}) f, int x) => f(x, by: 2) + f(x);
int callOrder(int Function(int, int) f) => f(say('a', 1), say('b', 2));
int plus(int x, {int by = 1}) => x + by;
T generic<T>(T Function<S>(S) f, T v) => f<T>(v);

int required(int? x) => x ?? (throw StateError('required'));
int positive(int x) => x > 0 ? x : throw ArgumentError('negative');
int inArgument(bool c) => plus(c ? 1 : throw StateError('argument'), by: 5);
int afterThrow(bool c) {
  if (c) throw say('thrown', FormatException('f'));
  return 1;
}

Never fail(String s) => throw StateError(s);
int never(int? x) => x ?? fail('never');

int castInt(Object? o) => o as int;
String? castNullable(Object? o) => o as String?;
String notNull(String? s) => s as String;
Base down(Object o) => (o as Derived);
bool isPairOfInt(Object o) => o is Pair<int, int>;
bool test<T>(Object? o) => o is T;
T checked<T>(Object? o) => o as T;

int cell(int n) {
  int state = 0;
  int before = n;
  try {
    state = 1;
    before = before + 1;
    if (n > 1) throw StateError('cell');
    state = 2;
  } finally {
    log.add('s$state b$before');
    state = state + 10;
  }
  before = before * 2;
  return state * 100 + before;
}

int cellInLoop(int n) {
  int done = 0;
  for (int i = 0; i < n; i++) {
    int step = i;
    try {
      step = step * 2;
      if (step == 2) continue;
      done = done + step;
    } finally {
      done = done + 100;
    }
  }
  return done;
}

int swapInTry(int a, int b) {
  try {
    final t = a;
    a = b;
    b = t;
  } finally {
    a = a * 10;
  }
  return a + b;
}

String attempt(Object? Function() f) {
  try {
    return '${f()}';
  } on StateError catch (e) {
    return e.message;
  } catch (e) {
    return e is TypeError ? 'TypeError' : 'error';
  }
}

void flush() {
  print(log.join(' '));
  log.clear();
}

/// O JavaScript procura o método antes de avaliar os argumentos: a checagem do receptor não pode ir para dentro deles.
class Vaso {
  int v = 1;
  int pega(int x) => v += x;
  Vaso eu(int x) => this;
}

class VasoFundo extends Vaso {
  @override
  int pega(int x) => v -= x;
  @override
  Vaso eu(int x) => Vaso();
}

int pelaChecagem(Vaso? q) {
  final a = q!.v;
  return q.pega(a);
}

int peloTipo(Object? o) {
  final a = (o as Vaso).v;
  return o.pega(a);
}

bool diz(String s, bool v) => say(s, v);

class Marca {
  Marca get ele => say('ele', this);
  int soma(int a, int b) => a * 10 + b;
}

// A condição tem chamadas e vem antes do receptor, que a usa no argumento.
int condicaoAntes(Marca m, bool a) {
  final c = a ? diz('sim', true) : diz('nao', false);
  return m.ele.soma(c ? 1 : 2, 3);
}

int emCadeia(Vaso? q, Vaso r) {
  final a = r.eu(q!.v).v;
  return q.eu(a).pega(q.pega(a));
}

String tentaVaso(int Function() f) {
  try {
    return '${f()}';
  } on TypeError {
    return 'TypeError';
  }
}

/// Escritas por setter: a de um alvo só é escrita no lugar da chamada; a que tem outro alvo, não.
class Dados {
  Object? dono;
  int voltas = 0;
}

class Vista {
  final Dados _d = Dados();
  Object? get dono => _d.dono;
  set dono(Object? v) => _d.dono = v;
  set voltas(int v) {
    if (v < 0) return;
    _d.voltas = v;
  }

  int get voltas => _d.voltas;
  set outra(int v) => _d.voltas = v;
}

class VistaFilha extends Vista {
  @override
  set outra(int v) => _d.voltas = -v;
}

final List<String> _passos = [];
T _passo<T>(String s, T v) {
  _passos.add(s);
  return v;
}

int escreve(Vista v, int n) {
  _passo('r', v).dono = _passo('v', n);
  final x = v.voltas = _passo('w', n - 2);
  v.outra = v.voltas + 1;
  return x;
}

String escreveNula(Vista? v) {
  try {
    (v as dynamic).dono = _passo('arg', 1);
    return 'ok';
  } catch (_) {
    return 'erro';
  }
}

void setters() {
  for (final v in [Vista(), VistaFilha()]) {
    for (final n in [1, 5]) {
      print('${escreve(v, n)} ${v.dono} ${v.voltas}');
    }
  }
  print('${escreveNula(null)} ${escreveNula(Vista())} $_passos');
}

void main() {
  print([
    for (final v in [Vaso(), VasoFundo(), null]) ...[
      tentaVaso(() => pelaChecagem(v)),
      tentaVaso(() => peloTipo(v)),
      tentaVaso(() => emCadeia(v, Vaso())),
    ],
    tentaVaso(() => peloTipo('x')),
  ]);
  print([condicaoAntes(Marca(), true), condicaoAntes(Marca(), false), log]);
  log.clear();
  final p = Pair<int, String>(1, 'b');
  final q = Pair.twice(1.5, b: true);
  print([p.a, p.b, p.flip().a, q.a, q.b, p.runtimeType == Pair<int, String>]);
  print([p.holds(1), p.holds('x'), p.flip().holds('x'), p.cast(3)]);
  print([Base('x').name, Derived('y').extra, Derived('z', extra: 4).extra]);
  flush();
  final s = Shouting();
  print(first(s));
  store(s, 1, 7);
  orderSet(s);
  print([order(s), s.inner]);
  flush();
  final h = Holder();
  print([h.isEmpty, h.push(4), h.push(5), h.last(), h.isEmpty]);
  store(h.own, 0, 8);
  h.fixed[1] = 3;
  print([h.own, h.fixed, first([5, 6])]);
  final m = {'a': 1};
  put(m, 'b');
  print([look(m, 'a'), look(m, 'b'), look(m, 'c')]);
  print([text('banana', 'an'), text('banana', ''), text('a', 'ba')]);
  print([search('abc', 'b'), search('abc', RegExp('^c')), search(1, 'b')]);
  print([unit('ab'), cut('hello', 1), cut('hello', 1, 3)]);
  print([among([1, null, 'a'], null), among([1.5], 1.5), among([1], '1')]);
  int n = 0;
  print([call0(() => ++n), call2(plus, 10), callOrder((a, b) => a - b)]);
  print([generic<int>(<S>(S x) => x as int, 6)]);
  flush();
  print([required(1), attempt(() => required(null)), attempt(() => positive(-1))]);
  print([positive(2), inArgument(true), attempt(() => inArgument(false))]);
  print([afterThrow(false), attempt(() => afterThrow(true)), never(2)]);
  print([attempt(() => never(null)), log]);
  log.clear();
  print([castInt(3), attempt(() => castInt('a')), attempt(() => castInt(null))]);
  print([castNullable(null), castNullable('s'), attempt(() => castNullable(1))]);
  print([notNull('s'), attempt(() => notNull(null)), down(Derived('d')).name]);
  print([attempt(() => down(Base('b'))), isPairOfInt(p), isPairOfInt(Pair(1, 2))]);
  print([test<int>(1), test<String>(1), test<int?>(null), test<List<int>>(<int>[])]);
  print([checked<int>(1), attempt(() => checked<String>(1)), checked<int?>(null)]);
  log.clear();
  print([cell(1), attempt(() => cell(2)), cellInLoop(4), swapInTry(1, 2)]);
  flush();
  setters();
}
