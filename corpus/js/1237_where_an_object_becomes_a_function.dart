// An object with a `call` method becomes a function where a function is expected:
// the whole expression is converted, and not the cases of a `switch` expression or
// the operand of an `await`. The same is true of the instantiation of a generic
// function, but the name of a declared function is instantiated where it is.
class Key {
  int call() => 4;
}

T id<T>(T x) => x;

typedef Id = T Function<T>(T);
typedef OnInt = int Function(int);

class Same {
  T call<T>(T x) => x;
}

class Holder {
  final Id field = id;
  final Id? other = id;
  Id get getter => id;
  static Id shared = id;
  T method<T>(T x) => x;
  static T of<T>(T x) => x;
}

class Derived extends Holder {
  List<OnInt?> inherited(int one) => [
        one == 1 ? super.method : id,
        one == 1 ? this.method : id,
        one == 1 ? method : id,
        super.field,
        super.getter,
      ];
}

extension Members on Holder {
  T torn<T>(T x) => x;
  Id get read => id;
}

int plus(int x) => x + 1;

R build<A, R>(R Function(A) make, A value) => make(value);

class Keeps {
  const Keeps(this.f);
  final OnInt f;
}

const Id constantId = id;

Id? noId() => null;

OnInt? noFunction() => null;

OnInt returned(bool b, Id f) => b ? f : f;

Future<OnInt> returnedLater(bool b, Id f) async => b ? f : f;

void show(OnInt? f) => print('${f is Id} ${f?.call(3)}');

Future<void> functions(int one) async {
  final Id g = id;
  final h = Holder();
  final Holder? maybe = one == 1 ? h : null;
  T Function<T>(T) a = id;
  U Function<U>(U) b = id;
  T local<T>(T x) => x;
  show(one == 1 ? g : h.field);
  show(one == 1 ? a : b);
  show(one == 1 ? g : null);
  show(one == 1 ? h.method : id);
  show(one == 1 ? local : id);
  show(one == 1 ? <T>(T x) => x : <T>(T x) => x);
  show(one == 1 ? (one == 2 ? g : h.field) : (noId() ?? g));
  show(noId() ?? g);
  show(noId() ?? b);
  show(noFunction() ?? id);
  show(switch (one) { 1 => g, _ => h.field });
  show(switch (one) { 1 => a, _ => b });
  show(switch (one) { 1 => h.method, _ => id });
  show(g..hashCode);
  show(h.other?..hashCode);
  show(maybe?.field);
  show(maybe?.method);
  show(maybe?.other);
  show(((one == 1 ? g : g)));
  show(one == 1 ? h.torn : plus);
  show(one == 1 ? Members(h).torn : plus);
  show(one == 1 ? Holder.of : plus);
  show(one == 1 ? id! : plus);
  show(one == 1 ? h.method! : plus);
  show(one == 1 ? (id..hashCode) : plus);
  show(one == 1 ? (local)! : plus);
  show(one == 1 ? (one == 1 ? id : local)! : plus);
  show(maybe?.method!);
  show(g!);
  show(one == 1 ? g : throw 'no');
  show(switch (one) { 1 => id, _ => plus });
  show(h.read);
  Derived().inherited(one).forEach(show);
  const keeps = [Keeps(constantId), Keeps(1 == 1 ? constantId : constantId)];
  show(keeps[0].f);
  print(identical(keeps[0], keeps[1]));
  print(build(one == 1 ? id : id, 5));
  show(await g);
  show(switch (one) { _ => await g });
  show(returned(one == 1, g));
  show(await returnedLater(one == 1, g));
  OnInt? f;
  f ??= one == 1 ? g : a;
  show(f);
  f = switch (one) { _ => a };
  show(f);
  var (OnInt c, int _) = (one == 1 ? g : b, 1);
  show(c);
  for (OnInt d in <OnInt>[g, if (one == 1) id else g, one == 1 ? a : b]) {
    show(d);
  }
  const OnInt k = 1 == 1 ? constantId : constantId;
  show(k);
  print(identical(k, const <OnInt>[constantId][0]));
  Object o = one == 1 ? g : 1;
  if (o is OnInt) show(o);
  if (o is Id) {
    o = g;
    print(o is Id);
  }
}

/// Without a context nothing is converted.
void free(int one) {
  final OnInt? f = noFunction();
  final Id g = id;
  final either = f ?? g;
  final chosen = one == 1 ? g : plus;
  final branches = switch (one) { 1 => g, _ => plus };
  print('${either is Id} ${chosen is Id} ${branches is Id}');
  print('${either.runtimeType == g.runtimeType}');
}

/// The instantiation of a constant is a constant, and that of a value chosen among
/// constants is not.
void constants(int n) {
  const OnInt k = constantId;
  final OnInt name = constantId;
  final OnInt tearOffs = n == 1 ? id : id;
  final OnInt chosen = n == 1 ? constantId : constantId;
  final OnInt branch = switch (n) { _ => constantId };
  final OnInt target = constantId..hashCode;
  final all = [name, tearOffs, noFunction() ?? id, chosen, branch, target];
  print(all.map((f) => identical(f, k)).toList());
  print(all.every((f) => f == k));
}

/// A constant pattern does not convert its constant to the type of the value.
String keyed(Map<int, int> m) => switch (m) {
      {name: _} => 'name',
      {one: var x} => 'one $x',
      _ => '-',
    };

const dynamic name = 'a';
const one = 1;

String compared(OnInt f, Object o) => switch ((f, o)) {
      (constantId, _) => 'constant',
      (id, constantId) => 'instantiated, generic',
      (id, _) => 'instantiated',
      _ => 'other',
    };

Stream<int Function()> stream(Key k) async* {
  yield k;
  yield switch (1) { _ => k };
}

Future<int Function()> later(Key k) async => switch (1) { _ => k };

Future<void> main() async {
  final k = Key();
  final n = [0, 1].length;
  final Key? q = [k, null].first;
  final int Function() a = q!;
  print(a());
  final int Function() fromSwitch = n == 2 ? (switch (n) { _ => k }) : k;
  print(fromSwitch());
  final int Function() fromNull = (switch (n) { 1 => k, _ => null }) ?? k;
  print(fromNull());
  final int Function() fromAwait = n == 2 ? await k : k;
  print(fromAwait());
  final List<int Function()> l = [
    switch (1) { _ => k },
    for (final x in [k]) await x,
  ];
  print(l.every((f) => f is! Key));
  print(await later(k) is! Key);
  print(await stream(k).every((f) => f is! Key));
  final int Function() b = switch (1) { _ => switch (2) {  _ => k} };
  print(b is! Key);
  final (int Function(),) r = (switch (1) {  _ => k},);
  print(r.$1 is! Key);
  int Function() c() => switch (1) { _ => k };
  print(c() is! Key);
  final awaited = await (switch (1) { _ => k });
  print(awaited is Key);
  await functions(n - 1);
  free(n - 1);
  constants(n - 1);
  print('${keyed({1: 5})} ${keyed({2: 5})}');
  print(compared(id, id));
  print(compared(constantId, 1));
  print(compared(plus, 1));
}
