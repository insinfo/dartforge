// A parameter of an extension type: a call that did not check the value checks it
// against the type that represents it.
import 'dart:async';

extension type const Name(String value) {}
extension type Names<T>(List<T> value) {}
extension type Any(Object? value) {}

extension type Later(FutureOr<int> value) {}
extension type Pair((int, String) value) {}
extension type Call(int Function(int) value) {}
extension type Maybe(int? value) {}
extension type Over(Name value) implements Name {}
extension type Count(int value) {}
extension type Ratio(double value) {}
extension type Flag(bool value) {}

// The type that represents these is deeper than the one written.
extension type Block<T>(List<List<List<List<T>>>> value) {}
extension type Poly(void Function<T>(List<T>) value) {}

class Setter<T> {
  Object? written;
  set x(T v) => written = v;
  void m(T v) => written = v;
}

class NamedSetter extends Setter<Name> {
  @override
  set x(Name v) => written = 'named $v';
  @override
  void m(Name v) => written = 'named $v';
}

class ListSetter extends Setter<Names<int>> {
  @override
  set x(Names<int> v) => written = 'names $v';
  @override
  void m(Names<int> v) => written = 'names $v';
}

class AnySetter extends Setter<Any> {
  @override
  set x(Any v) => written = 'any $v';
  @override
  void m(Any v) => written = 'any $v';
}

void named(Name v) => print('named $v');
void over(Over v) => print('over $v');
void names(Names<int> v) => print('names $v');
void any(Any v) => print('any ${v.value is Function ? 'function' : v}');
void later(Later v) => print('later ${v.value is int}');
void pair(Pair v) => print('pair $v');
void call(Call v) => print('call ${v.value(1)}');
void maybe(Maybe v) => print('maybe $v');
void optional([Name v = const Name('d')]) => print('optional $v');
void byName({required Name v}) => print('by name $v');
void generic<T>(Names<T> v) => print('generic $v');
void count(Count v) => print('count $v');
void ratio(Ratio v) => print('ratio $v');
void flag(Flag v) => print('flag $v');
void blocks((Block<Block<int>>,) v) => print('blocks');
void poly((Poly,) v) => print('poly');
void polyFunction(void Function<T>(List<T>) v) => print('poly function');

class Made {
  final Name n;
  Made(this.n);
  static void still(Name v) => print('still $v');
  Object? operator [](Name v) => 'at $v';
  bool take(Name v) => true;
}

String run(Object? Function() f) {
  try {
    return '${f()}';
  } on TypeError {
    return 'TypeError';
  }
}

void setters() {
  for (final Setter<Object?> b in [NamedSetter(), ListSetter(), AnySetter()]) {
    final dynamic d = b;
    for (final Object? v in ['s', 4, <int>[1], <Object?>[1], null]) {
      print([
        run(() {
          b.x = v;
          return b.written;
        }),
        run(() {
          b.m(v);
          return b.written;
        }),
        run(() {
          d.x = v;
          return b.written;
        }),
        run(() {
          d.m(v);
          return b.written;
        }),
      ]);
    }
  }
}

int twice(int x) => x * 2;

void main() {
  setters();
  final List<Object?> values = ['s', 4, <int>[1], <Object?>[1], (1, 'a'), (1, 2), twice, null, 1.5, true, <T>(List<T> x) {}];
  final List<dynamic> functions = [
    named, over, names, any, later, pair, call, maybe, optional, generic<int>, Made.still, Made.new,
    count, ratio, flag, blocks, poly, polyFunction,
  ];
  for (var i = 0; i < functions.length; i++) {
    for (final v in values) {
      final r = run(() => functions[i](v) is Made);
      if (r != 'null') print('$i $r');
    }
  }
  dynamic d = byName, m = Made(const Name('n'));
  for (final v in values) {
    print([run(() => d(v: v)), run(() => m[v]), run(() => m.take(v)), run(() => Function.apply(d, [], {#v: v}))]);
  }
}
