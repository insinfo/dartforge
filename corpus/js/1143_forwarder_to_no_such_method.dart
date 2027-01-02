// The method that forwards to `noSuchMethod`. An optional parameter without a
// default is `null` in the `Invocation` when omitted, and the method takes `null`
// whatever its type is. A covariant one keeps its type, and is checked.
extension type Name(String v) {}
// The order of the named arguments is not part of the case.
List<Object?> named(Invocation i) => [i.namedArguments.length, i.namedArguments[#n], i.namedArguments[#m]];
abstract class I {
  String s([String n]);
  String k({String n, int m});
  String o([Name n]);
  String g<T extends num>([T n, List<T> l]);
  String q([String? n, String m]);
  set p(String v);
}
class Mock implements I {
  noSuchMethod(Invocation i) => 'ok ${i.positionalArguments} ${named(i)}';
}
abstract class Partial implements I {
  noSuchMethod(Invocation i) => 'partial ${i.positionalArguments} ${named(i)}';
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
// The arguments and the result have the types of the class that forwards.
abstract class Typed<T> {
  T one();
  List<T> many();
  T get field;
  R m<R extends T>(R r);
  void q<R extends List<T>>();
  T named({required T a, T b});
  void operator []=(int i, T v);
}
class Answer implements Typed<String> {
  Object? answer;
  noSuchMethod(Invocation i) => answer;
}
class Keep<E> implements Typed<E> {
  Object? answer;
  noSuchMethod(Invocation i) => answer;
}
class Own<T> {
  Object? answer;
  noSuchMethod(Invocation i) => answer;
  void set(T x, [T y]);
  T read();
}
// The combined declaration is that of `Number`, and its parameter is covariant.
abstract class Whole32 {
  void put(covariant int x);
}
abstract class Number {
  void put(num x);
}
class Puts implements Number, Whole32 {
  noSuchMethod(Invocation i) {
    print(i.positionalArguments);
  }
}
// The bound of the redeclaration does not mention the class, and is checked.
abstract class Bound<T> {
  void test<S extends T>();
}
abstract class Narrowed implements Bound<String> {
  @override
  void test<S extends String>();
}
class Tests implements Narrowed {
  noSuchMethod(Invocation i) => print('entered');
}
abstract class Greets {
  String greet([String n]);
}
class Greeter implements Greets {
  noSuchMethod(Invocation i) => '${i.positionalArguments}';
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
  print([x.s.runtimeType, d.s.runtimeType, d.q.runtimeType]);
  print([d.k is String Function({String? n, int? m}), d.g is String Function<T extends num>([T?, List<T>?])]);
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
  typed();
  final Number number = Puts();
  number.put(1.5);
  final Bound<Object> bound = Tests();
  t(() {
    bound.test<int>();
    return 'not checked';
  });
  final greet = Greeter().greet;
  print(greet is String Function([String?]));
  t(() => (greet as dynamic)(null));
  final dynamic answer = Answer()..answer = 'answer';
  t(() => answer.m('a'));
}

void typed() {
  for (final Typed<Object> of in <Typed<Object>>[Answer(), Keep<String>()]) {
    final dynamic d = of;
    d.answer = 1;
    t(() => of.one());
    t(() => of.many());
    t(() => of.field);
    t(() => of.named(a: 'a', b: 'b'));
    d.answer = 'text';
    t(() => of.one());
    t(() => of.field);
    t(() => of.m<int>(1));
    t(() => of.m<String>('a'));
    t(() => d.m<int>(1));
    t(() => of.named(a: 'a'));
    t(() => of.named(a: 'a', b: 'b'));
    t(() => of.named(a: 1, b: 'b'));
    t(() => of.named(a: 'a', b: 1));
    t(() => d.q<List<String>>());
    t(() => d.q<List<int>>());
    t(() {
      of[0] = 1;
      return 'written';
    });
    t(() {
      of[0] = 'a';
      return 'written';
    });
    d.answer = <String>['x'];
    t(() => of.many());
  }
  final Own<Object> own = Own<String>();
  t(() {
    own.set('a', 'b');
    return 'set';
  });
  t(() {
    own.set('a');
    return 'set';
  });
  t(() {
    own.set(1, 'b');
    return 'set';
  });
  (own as dynamic).answer = 1;
  t(() => own.read());
}
