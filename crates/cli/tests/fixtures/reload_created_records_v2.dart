import 'dart:async';

class S<T> {
  const S();
}

class P extends S<String> {}

mixin M<T> {
  Type get of => T;
}

class X with M<String> {}

class K extends S<String> {
  const K();
}

final kept = <Object>[const K(), X()];
Object shared = (x: P(), y: 0);
(int, Object?) list = (0, P());
({int head, Object? tail}) named = (head: 0, tail: P());

bool same(Object? a, Object? b) => identical(a, b);

void main() {
  print('main');
  kept.length;
  for (var i = 0; i < 40; i++) {
    shared = (x: shared, y: shared);
  }
  for (var i = 0; i < 20; i++) {
    list = (i, list);
  }
  for (var i = 0; i < 20000; i++) {
    named = (head: i, tail: named);
  }
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

String inside(Object o) =>
    '${o is ({S<int> x, Object y})} ${o is ({S<String> x, Object y})}';

void tick() {
  Object o = shared;
  for (var i = 0; i < 40; i++) {
    o = (o as ({Object x, Object y})).y;
  }
  Object? a = list, b = named;
  for (var i = 0; i < 20; i++) {
    a = (a as (int, Object?)).$2;
  }
  for (var i = 0; i < 20000; i++) {
    b = (b as ({int head, Object? tail})).tail;
  }
  final last = [a as (int, Object?), b as ({int head, Object? tail})];
  print('v2 ${inside(o)} ${last.map((r) => '${r is (int, S<int>)} ${r is ({
            int head,
            S<int> tail
          })}').join(' ')} '
      '${same(kept[0], const K())} ${(kept[1] as X).of} ${X().of} ${kept[1] is M<int>}');
}
