// diverge-ddc: o DDC percorre a lista com o for…of do JavaScript, que não compara o tamanho
// prod-follows-vm: a referência da produção é o dart2js, que compara o tamanho a cada passo
// Every way a loop over a list can see the list change: the iterator of a list
// throws ConcurrentModificationError at the step after the change, with the
// list in the error, and a loop left before that step does not throw.
import 'dart:collection';
import 'dart:typed_data';

class H {
  final List<int> l = [1, 2, 3];
  List<int> m = [1, 2, 3];
  int f = 0;
  int walk() {
    for (f in l) {
      if (f == 2) l.add(9);
    }
    return f;
  }
}

const k = [1, 2, 3];
final List<int> top = [1, 2, 3];
String t(int Function() f) {
  try {
    return '${f()}';
  } on ConcurrentModificationError catch (e) {
    final o = e.modifiedObject;
    return 'CME(${o is List ? o : 'an iterable'})';
  } catch (e) {
    return 'other ${e.runtimeType}';
  }
}

int pattern(List<(int, int)> l) {
  var s = 0;
  for (final (a, b) in l) {
    s += a * b;
    if (a == 2) l.add((9, 9));
  }
  return s;
}

int declared(List<int> l) {
  int x = 0;
  var s = 0;
  for (x in l) {
    s += x;
    if (x == 2) l.add(9);
  }
  return s + x;
}

int element(List<int> l) => [for (final x in l) f(l, x)].length;
int elementPattern(List<(int, int)> l) => [
      for (final (a, _) in l)
        () {
          if (a == 1) l.add((3, 3));
          return a;
        }()
    ].length;
int elementDeclared(List<int> l) {
  var x = 0;
  return {for (x in l) f(l, x): x}.length;
}

int own() => [for (final x in top) f(top, x)].length;
int f(List<int> l, int x) {
  if (x == 2) l.add(9);
  return x;
}

int each(List<int> l) {
  var s = 0;
  l.forEach((x) {
    s += x;
    if (x == 2) l.add(9);
  });
  return s;
}

int spread(List<int> l) => [...l, ...l.map((x) => f(l, x))].length;
int cont(List<int> l) {
  var s = 0;
  for (final x in l) {
    if (x == 2) {
      l.add(9);
      continue;
    }
    s += x;
  }
  return s;
}

int label(List<int> l) {
  var s = 0;
  outer:
  for (final x in l) {
    for (final y in k) {
      if (y == 2 && l.length < 8) {
        l.add(9);
        continue outer;
      }
      s += x * y;
    }
  }
  return s;
}

int breakAfter(List<int> l) {
  var s = 0;
  for (final x in l) {
    s += x;
    if (x == 3) {
      l.add(9);
      break;
    }
  }
  return s;
}

int last(List<int> l) {
  var s = 0;
  for (final x in l) {
    s += x;
    if (x == 3) l.add(9);
  }
  return s;
}

int back(List<int> l) {
  var s = 0;
  for (final x in l) {
    s += x;
    l.add(9);
    l.removeLast();
  }
  return s;
}

int clear(List<int> l) {
  var s = 0;
  for (final x in l) {
    s += x;
    l.clear();
  }
  return s;
}

int empty(List<int> l) {
  var s = 0;
  for (final x in l) {
    s += x;
  }
  return s;
}

int thrown(List<int> l) {
  var s = 0;
  try {
    for (final x in l) {
      l.add(1);
      if (x == 1) throw 'x';
    }
  } catch (e) {
    s = 7;
  }
  return s;
}

int constant() {
  var s = 0;
  for (final x in k) {
    s += x;
  }
  for (final x in const [4, 5]) {
    s += x;
  }
  for (final x in [6, 7]) {
    s += x;
  }
  return s;
}

class Own extends ListBase<int> {
  final List<int> _l;
  Own(this._l);
  int get length => _l.length;
  set length(int n) => _l.length = n;
  int operator [](int i) => _l[i];
  void operator []=(int i, int v) => _l[i] = v;
  void add(int v) => _l.add(v);
}

class Up extends Iterable<int> {
  final List<int> l;
  Up(this.l);
  Iterator<int> get iterator => UpTo(l);
}

class UpTo implements Iterator<int> {
  final List<int> l;
  int i = -1;
  UpTo(this.l);
  int get current => l[i];
  bool moveNext() => ++i < l.length;
}

class Quiet {
  final List<int> l = [1, 2, 3];
  int get value {
    if (l.length < 8) l.add(4);
    return 0;
  }
}

int quiet(Quiet q) {
  var s = 0;
  for (final x in q.l) {
    s += x + q.value;
  }
  return s;
}

int ownList(List<int> l) {
  var s = 0;
  for (final x in l) {
    s += x;
    if (x == 2) l.add(9);
  }
  return s;
}

int iterable(Iterable<int> i, List<int> l) {
  var s = 0;
  for (final x in i) {
    s += x;
    if (x == 2 && l.length < 5) l.add(9);
  }
  return s;
}

int any(dynamic d) {
  var s = 0;
  for (final int x in d) {
    s += x;
    if (x == 2) d.add(9);
  }
  return s;
}

int twice(List<int> l) {
  var s = 0;
  for (final x in l) {
    for (final y in l) {
      s += x * y;
      if (x == 2 && y == 2) l.removeAt(0);
    }
  }
  return s;
}

int other(List<int> l) {
  var s = 0;
  var m = l;
  for (final x in m) {
    s += x;
    m = [7];
    m.add(x);
  }
  return s;
}

int bytes() {
  final b = Uint8List.fromList([1, 2, 3]);
  var s = 0;
  for (final x in b) {
    s += x;
    b[2] = 9;
  }
  return s;
}

int returned(List<int> l) {
  for (final x in l) {
    l.add(x);
    if (x == 1) return x;
  }
  return 0;
}

int during(List<int> l) {
  var s = 0;
  for (final x in l) {
    try {
      if (x == 2) continue;
      s += x;
    } finally {
      if (l.length < 8) l.add(5);
    }
  }
  return s;
}

List<void Function()> closures(List<int> l) =>
    [for (final x in l) () => print('closure $x')];
Iterable<int> gen(List<int> l) sync* {
  for (final x in l) {
    yield x;
  }
}

int generator(List<int> l) {
  var s = 0;
  for (final x in gen(l)) {
    s += x;
    if (x == 2) l.add(9);
  }
  return s;
}

Future<int> later(List<int> l) async {
  var s = 0;
  for (final x in l) {
    await null;
    s += x;
    if (x == 2) l.add(9);
  }
  return s;
}

Future<int> elementLater(List<int> l) async =>
    [for (final x in l) await Future.value(f(l, x))].length;
void main() async {
  List<int> n() => [1, 2, 3];
  List<(int, int)> p() => [(1, 1), (2, 2)];
  print(t(() => pattern(p())));
  print(t(() => declared(n())));
  print(t(() => H().walk()));
  print(t(() => element(n())));
  print(t(() => elementPattern(p())));
  print(t(() => elementDeclared(n())));
  print(t(own));
  print(t(() => each(n())));
  print(t(() => spread(n())));
  print(t(() => cont(n())));
  print(t(() => label(n())));
  print(t(() => breakAfter(n())));
  print(t(() => last(n())));
  print(t(() => back(n())));
  print(t(() => clear(n())));
  print(t(() => empty([])));
  print(t(() => quiet(Quiet())));
  print(t(() => ownList(Own(n()))));
  print(t(() {
    final l = n();
    return iterable(l, l);
  }));
  print(t(() {
    final l = n();
    return iterable(Up(l), l);
  }));
  print(t(() {
    final l = n();
    return iterable(UnmodifiableListView(l), l);
  }));
  print(t(() => any(n())));
  print(t(() => twice(n())));
  print(t(() => other(n())));
  print(t(bytes));
  print(t(() => returned(n())));
  print(t(() => during(n())));
  for (final f in closures(n())) {
    f();
  }
  print(t(() => thrown(n())));
  print(t(constant));
  print(t(() => generator(n())));
  for (final g in [later, elementLater]) {
    try {
      print(await g(n()));
    } on ConcurrentModificationError catch (e) {
      print('CME(${e.modifiedObject})');
    }
  }
  loops();
}

class G {
  final List<int> l = [1, 2, 3];
  List<int> m = [1, 2, 3];
}

String c(int Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return '${e is ConcurrentModificationError}';
  }
}

int local() {
  final l = [1, 2, 3];
  var s = 0;
  for (final x in l) {
    s += x;
    if (x == 2) l.add(9);
  }
  return s;
}

int final_() {
  final l = [1, 2, 3];
  var s = 0;
  for (final x in l) {
    s += x;
    if (x == 3) l.add(9);
  }
  return s;
}

int rem() {
  final l = [1, 2, 3];
  var s = 0;
  for (final x in l) {
    s += x;
    if (x == 1) l.removeLast();
  }
  return s;
}

int param(List<int> l) {
  var s = 0;
  for (final x in l) {
    s += x;
    if (x == 2) l.add(9);
  }
  return s;
}

int field(G h) {
  var s = 0;
  for (final x in h.l) {
    s += x;
    if (x == 2) h.l.add(9);
  }
  return s;
}

int field2(G h) {
  var s = 0;
  for (final x in h.m) {
    s += x;
    if (x == 2) h.m.clear();
  }
  return s;
}

int iter(Iterable<int> l, List<int> k) {
  var s = 0;
  for (final x in l) {
    s += x;
    if (x == 2) k.add(9);
  }
  return s;
}

int brk() {
  final l = [1, 2, 3];
  var s = 0;
  for (final x in l) {
    s += x;
    if (x == 2) {
      l.add(9);
      break;
    }
  }
  return s;
}

void loops() {
  final k = [1, 2, 3], s = {1, 2, 3};
  print([
    c(local),
    c(final_),
    c(rem),
    c(() => param([1, 2, 3])),
    c(() => field(G())),
    c(() => field2(G())),
    c(() => iter(k, k)),
    c(() => iter(k.map((x) => x), k)),
    c(brk)
  ]);
  print(c(() {
    var n = 0;
    for (final x in s) {
      n += x;
      if (x == 2) s.add(8);
    }
    return n;
  }));
}
