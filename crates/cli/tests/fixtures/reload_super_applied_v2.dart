import 'dart:async';
import 'dart:collection';

typedef Use = Object? Function();

int made = 0;

class B {
  int field = 100;
  String m() => 'B2.m';
  List<Use> uses() => [];
}

mixin T on B {
  int field = made++;
  String m() => 'T ${super.m()}';
  List<Use> uses() => [
        ...super.uses(),
      ];
}

class P extends B with T {
  String m() => "P.m";
}

class Q extends P with T {}

mixin Named on Enum {
  String label() => 'label2 ${super.index}';
  Use text() => () => 'named2 ${super.toString()}';
}

enum Color with Named {
  red,
  green;

  String toString() => 'Color2 ${super.toString()}';
}

class S {
  String take(covariant Object a) => 'S $a';
}

class R extends S {
  String take(String a) => 'R2 $a';
}

mixin V on S {
  Map<String, Use> taken() => {};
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
  int get length => 42;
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
  saved['named'] = text;
  Timer.periodic(Duration(milliseconds: 20), (t) => tick());
}

void tick() {
  final out = [for (final e in saved.entries) '${e.key} ${t(e.value)}'];
  print('v2 ${out.join(', ')}');
}
