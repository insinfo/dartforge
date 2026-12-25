// The tear-off of an instance method of an extension, or of an extension type,
// evaluates the receiver once, when it is torn off, and keeps it: also in a
// loop, with a method that has type parameters or optional ones, and through
// the type arguments of the extension.
extension Plain on int {
  int add(int x) => x + this;
  X generic<X>(X x) {
    print('generic $this $X');
    return x;
  }

  String optional(int a, [int b = 20, int? c]) => '$this $a $b $c';
  String named(int a, {int b = 20, required int c}) => '$this $a $b $c';
  int Function(int) get ofThis => add;
  List<int Function(int)> closures() => [for (var i = 0; i < 2; i++) add];
}

extension OfList<T> on List<T> {
  T head() => first;
  void put(T x) => add(x);
  Map<T, S> pair<S>(S s) => {first: s};
  String types<S>() => '$T $S';
}

extension type Type(int i) {
  int add(int x) => x + i;
  X generic<X>(X x) {
    print('generic $i $X');
    return x;
  }

  String optional(int a, [int b = 20, int? c]) => '$i $a $b $c';
  String named(int a, {int b = 20, required int c}) => '$i $a $b $c';
  int Function(int) get ofThis => add;
}

extension type OfType<T>(List<T> l) {
  Map<T, S> pair<S>(S s) => {l.first: s};
  String types<S>() => '$T $S';
}

int evaluated = 0;
int next() => ++evaluated;
Type nextType() => Type(++evaluated);

String nested<S>(List<S> l) => (l.types<int>)();
String nestedType<S>(List<S> l) => (OfType(l).types<int>)();
Map<S, int> Function(int) nestedPair<S>(List<S> l) => l.pair;

void main() async {
  final fs = <int Function(int)>[];
  for (final e in [1, 2, 3]) {
    fs.add(e.add);
    fs.add(Plain(e).add);
    fs.add(Type(e).add);
  }
  print([for (final f in fs) f(10)]);

  var i = 0;
  final gs = [
    for (; i < 3; i++) ...[i.add, Type(i).add]
  ];
  print([for (final f in gs) f(10)]);

  // The receiver has an effect: once for each tear-off, not for each call.
  final a = next().add, b = nextType().add;
  print([a(1), a(1), b(1), b(1), evaluated]);
  final hs = <X Function<X>(X)>[];
  while (i < 6) {
    hs.add((i++).generic);
    hs.add(Type(i++).generic);
  }
  for (final h in hs) {
    h('x');
    h<num>(1);
  }
  final int Function(int) instantiated = next().generic;
  print([instantiated(1), instantiated(2), evaluated]);

  // The variable changes after the tear-off.
  var n = 1;
  var t = Type(1);
  final f = n.add, g = t.add;
  n = 100;
  t = Type(100);
  print([f(1), g(1)]);

  final o = 5.optional, p = Type(5).optional;
  print([o(1), o(1, 2), o(1, 2, 3), p(1), p(1, 2), p(1, 2, 3)]);
  final q = 5.named, r = Type(5).named;
  print([q(1, c: 3), q(1, c: 3, b: 2), r(1, c: 3), r(1, b: 2, c: 3)]);
  final dynamic d = next().optional;
  print([d(1), d(1, 2), d is String Function(int), evaluated]);

  print([5.ofThis(1), Type(5).ofThis(1)]);
  print([for (final f in 5.closures()) f(1)]);

  final lists = [
    ['a'],
    ['b']
  ];
  final heads = [for (final l in lists) l.head];
  print([for (final h in heads) h()]);
  final puts = [for (final l in lists) (l..add('c')).put];
  for (final put in puts) put('d');
  print(lists);
  print([
    nested(['a']),
    nested([1.5]),
    nestedType(['a']),
    nested(lists)
  ]);
  print(nestedPair(['k'])(1));
  final pairs = [for (final l in lists) OfType(l).pair<int>];
  print([for (final p in pairs) p(1)]);

  int? maybe = 1;
  final some = maybe?.add;
  maybe = null;
  print([some?.call(1), maybe?.add]);
  final later = (await Future.value(7)).add;
  print([later(1), later(2)]);
  final all = [for (var j = 0; j < 2; j++) (await Future.value(Type(j))).add];
  print([for (final f in all) f(1)]);
  print([1, 2, 3].map(10.add).toList());
}
