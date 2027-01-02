import 'dart:async';

class A {}

class B {}

mixin M {}

class Holder<E> {
  Type get type => E;
  bool has(Object? o) => o is E;
}

class I<T> {}

class C extends B implements A {}

class D extends C {}

class G extends Holder<int> with M implements I<int> {}

enum K implements A { one }

final kept = <Object>[C(), D(), G(), K.one];

/// The text of these does not change: what they remember has to.
bool isA(Object? o) => o is A;
bool isM(Object? o) => o is M;
bool isInt(Object? o) => o is I<int>;
bool isText(Object? o) => o is I<String>;
bool has<T>(Object? o) => o is T;
String cast(Object? o) {
  try {
    o as A;
    return 'A';
  } on TypeError {
    return 'error';
  }
}

String add(List<Object> l, Object o) {
  try {
    l.add(o);
    return 'added';
  } on TypeError {
    return 'error';
  }
}

String caught(Object o) {
  try {
    throw o;
  } on A {
    return 'A';
  } catch (_) {
    return 'other';
  }
}

String report() {
  final g = kept[2] as Holder;
  return [
    for (final o in kept)
      '${isA(o)} ${isM(o)} ${isInt(o)} ${isText(o)} ${has<A>(o)} ${has<I<int>>(o)} '
          '${cast(o)} ${add(<A>[], o)} ${caught(o)}',
    '${g.type} ${g.has(1)} ${g.has('a')} ${kept.whereType<A>().length}',
    '${<C>[] is List<A>} ${<D>[] is List<A>}',
  ].join('; ').replaceAll('true', 't').replaceAll('false', 'f');
}

void main() {
  print('main');
  report();
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v1 ${report()}');
