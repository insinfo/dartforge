// An optional parameter without a default, in a method that only `noSuchMethod`
// answers: omitted, it is `null` in the `Invocation`, and the method takes `null`
// whatever its type is. A covariant one keeps its type.
extension type Name(String v) {}
abstract class I {
  String s([String n]);
  String k({String n, int m});
  String o([Name n]);
  String g<T extends num>([T n, List<T> l]);
  String q([String? n, String m]);
  set p(String v);
}
class Mock implements I {
  noSuchMethod(Invocation i) => 'ok ${i.positionalArguments} ${i.namedArguments}';
}
abstract class Partial implements I {
  noSuchMethod(Invocation i) => 'partial ${i.positionalArguments} ${i.namedArguments}';
}
class Whole extends Partial {
  String s([covariant String n = 'default']) => 'whole $n';
}
abstract class Of<T> {
  String c([T x]);
  String v([covariant String x]);
}
class MockOf implements Of<String> {
  noSuchMethod(Invocation i) => 'ok ${i.positionalArguments}';
}
void t(Object? Function() f) {
  try {
    print(f());
  } on TypeError {
    print('TypeError');
  }
}
void main() {
  for (final I x in [Mock(), Whole()]) {
    dynamic d = x;
    t(() => x.s());
    t(() => d.s());
    t(() => d.s(null));
    t(() => d.s(1));
    t(() => d.s('a'));
    t(() => x.k());
    t(() => x.k(m: 1));
    t(() => d.k());
    t(() => d.k(n: null));
    t(() => d.k(n: 'b'));
    t(() => x.o());
    t(() => d.o());
    t(() => d.o(null));
    t(() => x.g<int>());
    t(() => d.g<int>());
    t(() => d.g<int>(null));
    t(() => d.g<int>(1, <num>[]));
    t(() => x.q());
    t(() => d.q('a'));
    t(() => d.q(null, null));
  }
  final f = Mock().s, h = (Mock() as I).k;
  t(() => f());
  t(() => h());
  t(() => (f as dynamic)(null));
  final I x = Mock();
  final dynamic d = x;
  print([x.s.runtimeType, d.s.runtimeType, d.k.runtimeType, d.g.runtimeType, d.q.runtimeType]);
  print([x.s is String Function([String?]), d.k is String Function({String? n}), d.o is String Function([Object?])]);
  print(Whole().s.runtimeType);
  t(() => Function.apply(d.s, [null]));
  final Of<Object> of = MockOf();
  t(() => of.c());
  t(() => of.v());
  t(() => of.c('a'));
  t(() => of.c(1));
  t(() => (of as dynamic).c(null));
  print([of.c.runtimeType, of.v.runtimeType]);
}
