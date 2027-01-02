// The index of `a[i] op= v` is converted as a whole, whatever its form, and each of
// `[]` and `[]=` converts it for itself: the other operator takes the object, or the
// generic function. Only the name of a declared function is instantiated where it is.
class Key {
  int call() => 4;
}

enum Level implements Key {
  one;

  @override
  int call() => 1;
}

class Reads {
  int operator [](int Function() k) => k();
}

class Sink extends Reads {
  void operator []=(Object k, int v) => print('${k is Key} $v');
}

class Other {
  int operator [](Object k) => k is Key ? 1 : 2;
  void operator []=(int Function() k, int v) => print('${k()} $v');
}

const constant = Level.one;

Key? none() => null;

T id<T>(T x) => x;

typedef Id = T Function<T>(T);
typedef OnInt = int Function(int);

class Generic extends GenericBase {
  void ofSuper(Id g) {
    super[g] += 1;
    super[id] += 1;
  }
}

class GenericBase {
  int operator [](OnInt f) => f(4);
  void operator []=(Object f, int v) => print('${f is Id} $v');
}

class Instantiates {
  int operator [](Object f) => f is Id ? 1 : 2;
  void operator []=(OnInt f, int v) => print('${f is Id} ${f(v)}');
}

class Twice {
  int operator [](OnInt f) => f(5);
  void operator []=(String Function(String) f, int v) => print(f('$v'));
}

class Maybe {
  int? operator [](Object f) => f is Id ? null : 1;
  void operator []=(OnInt f, int? v) => print('${f is Id} $v');
}

class Nested {
  int operator [](Object f) => f is Id ? 1 : f as int;
  void operator []=(Object f, int v) => print('${f is OnInt} $v');
}

class Same {
  T call<T>(T x) => x;
}

class Holder {
  final Id field = id;
  Id get getter => id;
  static Id shared = id;
  T method<T>(T x) => x;
}

extension Ext on Holder {
  int operator [](OnInt f) => f(6);
  void operator []=(Object f, int v) => print('${f is Id} $v');
}

const Id constantId = id;

Id? noId() => null;

void ofVariable<T>(T f) {
  if (f is Id) Instantiates()[f as Id] += 1;
}

Future<void> indexes(int one) async {
  final Object f = id;
  final Id g = id;
  final Id? n = [g, null].first;
  final h = Holder();
  T local<T>(T x) => x;
  Generic()[f as Id] += 1;
  Generic()[g] += 1;
  Generic()[id] += 1;
  Generic()[local] += 1;
  Generic()[h.field] += 1;
  Generic()[h.getter] += 1;
  Generic()[h.method] += 1;
  Generic()[Holder.shared] += 1;
  Generic()[constantId] += 1;
  Generic()[[g][0]] += 1;
  Generic()[n!] += 1;
  Generic()[one == 1 ? id : id] += 1;
  Generic()[one == 1 ? g : h.field] += 1;
  Generic()[noId() ?? g] += 1;
  Generic()[switch (one) { _ => g }] += 1;
  Generic()[switch (one) { _ => id }] += 1;
  Generic()[await g] += 1;
  Generic()[await id] += 1;
  Generic()[g..hashCode] += 1;
  Generic()[id..hashCode] += 1;
  Generic()[(g)] += 1;
  Generic()[g.call] += 1;
  Generic()[<T>(T x) => x] += 1;
  Generic()[Same()] += 1;
  Generic()[Same().call] += 1;
  Id l;
  Generic()[l = id] += 1;
  Generic()[l = g] += 1;
  if (f is Id) Generic()[f] += 1;
  Generic()[g]++;
  print(Generic()[g]++);
  print(++Generic()[h.getter]);
  print(Generic()[g] += 2);
  Instantiates()[g] += 1;
  Instantiates()[id] += 1;
  Instantiates()[one == 1 ? id : local] += 1;
  Instantiates()[switch (one) { _ => g }] += 1;
  print(Instantiates()[await g]++);
  final t = Twice();
  t[g] += 1;
  t[noId() ?? h.getter] += 1;
  final m = Maybe();
  m[g] ??= 1;
  print(m[g] ??= 2);
  Ext(h)[g] += 1;
  h[g] += 1;
  Holder? none;
  none?[g] += 1;
  // One compound assignment inside another.
  final s = Nested();
  s[s[g] += 1] += 1;
  s[g] += (Generic()[g] += 1);
  // A closure whose body is inferred more than once.
  print([1, 2].map((x) => Generic()[g] += x).toList());
  ofVariable(g);
  Generic().ofSuper(g);
}

Future<void> main() async {
  final k = Key();
  final n = [0, 1].length;
  final Key? q = [k, null].first;
  Sink()[q!] += 1;
  Sink()[switch (n) { 2 => Key(), _ => k }] += 1;
  Sink()[await k] += 1;
  Sink()[await Future.value(k)] += 1;
  Sink()[n == 2 ? k : Key()] += 1;
  Sink()[none() ?? k] += 1;
  Sink()[k..call()] += 1;
  Sink()[(n == 2 ? (switch (n) { _ => k }) : k)] += 1;
  Sink()[switch (n) { 1 => throw 'no', _ => await k }] += 1;
  Other()[switch (n) { 2 => Key(), _ => k }] += 1;
  Other()[await k] += 1;
  Other()[none() ?? k] += 1;
  Other()[k..call()] += 1;
  Sink()[id(k)] += 1;
  Sink()[id<Key>(switch (1) { _ => k })] += 1;
  Sink()[Level.one] += 1;
  Sink()[constant] += 1;
  Sink()[(k,).$1] += 1;
  Sink()[[k][0]] += 1;
  Sink()[<String, Key>{'a': k}['a']!] += 1;
  Sink()[await id<Future<Key>>(Future.value(k))] += 1;
  await indexes(n - 1);
}
