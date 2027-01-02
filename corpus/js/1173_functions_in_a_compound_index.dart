// The index of `a[i] op= v` is evaluated once, and `[]` and `[]=` convert it each
// for itself: an object with a `call` method becomes a function only for the
// operator that takes one.
import 'dart:async';

class Key {
  Key(this.n);
  final int n;
  int call() => n;
  @override
  String toString() => 'Key $n';
}

class Generic {
  T call<T>(T x) => x;
}

T same<T>(T x) => x;

extension type Wrapped(int n) implements Object {
  int call() => n + 100;
}

// The `call` is inherited, and nothing else uses it.
extension type Parent(int n) implements Object {
  int call() => n + 200;
}

extension type Heir(int n) implements Parent {}

extension type OtherParent(int n) implements Object {
  int call() => n + 300;
}

extension type OtherHeir(int n) implements OtherParent {}

String shown(Object? k) => switch (k) {
      Key _ => 'key',
      Generic _ => 'generic',
      int Function(int) f => 'int function ${f(3)}',
      int Function() f => 'function ${f()}',
      int _ => 'number',
      _ => 'other',
    };

int reads = 0;

Key key(int n) {
  reads++;
  return Key(n);
}

class Values {
  int? last = 0;
  int value(String operator, Object? k) {
    print('$operator ${shown(k)}');
    return 10;
  }

  void write(String operator, Object? k, Object? v) {
    print('$operator ${shown(k)} $v');
  }
}

class ReadsFunction extends Values {
  int operator [](int Function() k) => value('[]', k);
}

class Both extends ReadsFunction {
  void operator []=(Object k, int v) => write('[]=', k, v);

  void throughSuper(Key k) {
    super[k];
    this[k] += 1;
  }
}

class ReadsObject extends Values {
  int operator [](Object k) => value('[]', k);
}

class WritesFunction extends ReadsObject {
  void operator []=(int Function() k, int v) => write('[]=', k, v);
}

class Overridden extends WritesFunction {
  @override
  void operator []=(Object k, int v) => write('[]=', k, v);

  void viaSuper(Key k) {
    super[k] += 1;
    super[k]++;
    print(super[k]++);
  }
}

class TwoFunctions extends Values {
  Object? kept;
  int operator [](int Function() k) {
    kept = k;
    return value('[]', k);
  }

  void operator []=(Function k, int v) {
    write('[]=', k, v);
    print('${kept == k}');
  }
}

class Instantiated extends ReadsObject {
  void operator []=(int Function(int) k, int v) => write('[]=', k, v);
}

class InstantiatedRead extends Values {
  int operator [](int Function(int) k) => value('[]', k);
  void operator []=(Object k, int v) => write('[]=', k, v);
}

class Empty extends Values {
  int? operator [](Object k) {
    print('[] ${shown(k)}');
    return null;
  }

  void operator []=(int Function() k, int? v) => write('[]=', k, v);
}

class Full extends ReadsObject {
  void operator []=(int Function() k, int? v) => write('[]=', k, v);
}

extension type View(Both b) implements Both {
  int operator [](Object k) => b.value('view []', k);
}

extension Ext on Values {
  int operator [](int Function() k) => value('ext []', k);
  void operator []=(Object k, int v) => write('ext []=', k, v);
}

void bounded<T extends Key>(Both b, T k) {
  b[k] += 1;
}

void promoted<T>(WritesFunction b, T k) {
  if (k is Key) b[k] += 1;
}

Future<void> later(Both b) async {
  b[await Future.value(Key(9))] += await Future.value(1);
  print(b[await Future.value(Key(9))]++);
}

Future<void> main() async {
  final b = Both();
  final w = WritesFunction();
  final k = Key(4);
  b[k] += 1;
  b[k]++;
  --b[k];
  print(b[k] += 2);
  print(b[k]++);
  print(++b[k]);
  b[(k)] += 3;
  w[k] += 1;
  w[k]++;
  print(w[k] += 2);
  print(w[k]--);
  w[key(5)] += 1;
  b[key(6)] += 1;
  print(reads);
  b[reads > 2 ? k : key(7)] += 1;
  print(reads);
  b.throughSuper(k);
  final o = Overridden()..viaSuper(k);
  o[k] += 1;
  TwoFunctions()[k] += 1;
  final i = Instantiated();
  i[Generic()] += 1;
  i[same] += 1;
  final r = InstantiatedRead();
  r[Generic()] += 1;
  r[same] += 1;
  final e = Empty();
  e[k] ??= 5;
  print(e[k] ??= 6);
  e[key(8)] ??= 7;
  print(reads);
  final v = View(b);
  v[k] += 1;
  v[k]++;
  final Values x = Values();
  x[k] += 1;
  Ext(x)[k] += 1;
  Both? none;
  none?[k] += 1;
  none = b;
  none?[k] += 1;
  b..[k] += 1;
  b[Wrapped(1)] += 1;
  w[Wrapped(2)] += 1;
  bounded(b, k);
  promoted(w, k);
  final map = <int Function(), int>{};
  map[k] ??= 1;
  map[k] ??= 2;
  map[k.call] = (map[k.call] ?? 0) + 1;
  print(
      '${map.length} ${map.keys.every((f) => f is! Key)} ${map.values.first}');
  b[Heir(3)] += 1;
  w[OtherHeir(4)] += 1;
  final full = Full();
  full[k] ??= 9;
  print(full[k] ??= 9);
  await later(b);
  final m = MaybeLater();
  m[k] += 1;
  print(m[k]++);
  // The two conversions make two functions: of an object, equal ones; of an
  // extension type, not.
  final t = Twice();
  t[k] += 1;
  t[Wrapped(3)] += 1;
}

/// `[]` takes the function or a future of it.
class MaybeLater {
  int operator [](FutureOr<int Function()> f) => f is Function ? 1 : 0;
  void operator []=(Object k, int v) => print('${k is Key} $v');
}

class Twice {
  Object? read;

  int operator [](int Function() f) {
    read = f;
    return f();
  }

  void operator []=(int Function() f, int v) => print('${read == f} $v');
}
