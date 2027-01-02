// Closures of the first version use `super` in an enum, in a mixin that a class has twice and
// in one whose superclass takes less than its `on` type, after the edit of what is above.
import 'dart:async';
import 'dart:collection';

typedef Use = Object? Function();

int made = 0;

class B {
  int field = 100;
  String m() => 'B.m';
  List<Use> uses() => [];
}

mixin T on B {
  int field = made++;
  String m() => 'T ${super.m()}';
  List<Use> uses() => [
        ...super.uses(),
        () => super.m(),
        () => super.field,
        () => (super.m)(),
        () => super.field = super.field,
      ];
}

class P extends B with T {}

class Q extends P with T {}

mixin Named on Enum {
  String label() => 'label ${super.index}';
  Use text() => () => 'named ${super.toString()}';
}

enum Color with Named {
  red,
  green;

  String toString() => 'Color ${super.toString()}';
  Map<String, Use> uses() => {
        'text': () => super.toString(),
        'text function': () => (super.toString)(),
        'index': () => super.index,
        'label': () => super.label(),
        'hash': () => super.hashCode == hashCode,
        'equal': () => super == Color.green,
      };
}

class S {
  String take(covariant Object a) => 'S $a';
}

class R extends S {
  String take(int a) => 'R $a';
}

mixin V on S {
  Map<String, Use> taken() => {
        'take': () => super.take('x'),
        'take function': () =>
            '${(super.take as Function).runtimeType} ${super.take('y')}',
      };
}

class W extends R with V {}

class Z extends S with V {}

mixin Counted on Iterable<int> {
  Use count() => () => super.length;
}

class OfSdk extends IterableBase<int> with Counted {
  Iterator<int> get iterator => [1, 2].iterator;
}

class Long extends IterableBase<int> {
  Iterator<int> get iterator => [1, 2].iterator;
  int get length => 41;
}

class OfLong extends Long with Counted {}

final q = Q();
final saved = <String, Use>{};
final Use text = Color.green.text();

String t(Use f) {
  try {
    return '${f()}';
  } catch (e) {
    return e is TypeError ? 'TypeError' : '${e.runtimeType}';
  }
}

void main() {
  print('main');
  for (final (i, f) in q.uses().indexed) {
    saved['use $i'] = f;
  }
  saved.addAll(Color.green.uses());
  W().taken().forEach((k, f) => saved['W $k'] = f);
  Z().taken().forEach((k, f) => saved['Z $k'] = f);
  saved['named'] = text;
  saved['sdk length'] = OfSdk().count();
  saved['length'] = OfLong().count();
  Timer.periodic(Duration(milliseconds: 20), (t) => tick());
}

void tick() {
  final out = [for (final e in saved.entries) '${e.key} ${t(e.value)}'];
  print('v1 ${out.join(', ')}');
}
