// The test of a record looks at its fields only as deep as the type goes: neither a long
// chain of records nor one that has the same record in many places changes that.
import 'dart:async';

Object? chain(int n) {
  Object? l;
  for (var i = 0; i < n; i++) {
    l = (i, l);
  }
  return l;
}

Object? named(int n) {
  Object? l;
  for (var i = 0; i < n; i++) {
    l = (head: i, tail: l);
  }
  return l;
}

Object shared(int n) {
  Object r = (1, 'a');
  for (var i = 0; i < n; i++) {
    r = (r, r);
  }
  return r;
}

class Box<T> {
  T? value;
  bool holds(Object? x) => x is T;
  void put(Object? x) => value = x as T;
}

String of(Object? x) => [
      x is Record,
      x is (Object?, Object?),
      x is (int, Object?),
      x is (String, Object?),
      x is (Object, Object),
      x is ((Object, Object), Record),
      x is (int, (int, (int, Object?)?)?),
      x is (Object?, Object?, Object?),
      x is (Object?,),
      x is ({Object? head, Object? tail}),
      x is ({int head, ({int head, Object? tail})? tail}),
      x is (int, Object?)?,
      x is FutureOr<(int, Object?)>,
      x is FutureOr<(String, Object?)?>,
      x is Future<(int, Object?)>,
      x is Function,
      x is Comparable,
      x is List<Object?>,
    ].map((b) => b ? 't' : 'f').join();

String tried(void Function() f) {
  try {
    f();
    return 'ok';
  } on TypeError {
    return 'no';
  }
}

String matched(Object? x) => switch (x) {
      (int a, null) => 'last $a',
      (int a, (int b, _)) => '$a $b',
      (Record _, Record _) => 'records',
      (head: int a, tail: _) => 'head $a',
      _ => 'other',
    };

void main() {
  final values = <Object?>[
    (1, null),
    (1, 'a'),
    ('a', 1),
    (1, (2, (3, null))),
    (1, (2, ('a', null))),
    (1, 2, 3),
    (1,),
    (null, null),
    (head: 1, tail: null),
    (head: 1, tail: (head: 'a', tail: null)),
    (1.5, [1]),
  ];
  final generic = Box<(int, Object?)>();
  for (final x in values) {
    print(
        '${tried(() => generic.put(x))} ${tried(() => x as (Object, Record))} '
        '${tried(() => x as ({int head, Object? tail}))}');
  }
  final long = chain(100000);
  generic.put(long);
  print((long as (Object, Record)).$1);
  for (final x in [...values, long, named(100000), shared(60)]) {
    print('${of(x)} ${matched(x)} ${generic.holds(x)} '
        '${(field: x, other: 1) is ({Record field, int other})}');
  }
}
