// A record with named fields keeps no type of its own in production: the tests,
// `runtimeType`, the texts, the equality and the messages between isolates take it
// from the fields. Fields of patterns are read in place.
import 'dart:isolate';

typedef Range = ({int lo, int hi});

class Box<T> {
  final T value;
  Box(this.value);
  @override
  String toString() => 'Box<$T>($value)';
}

@pragma('vm:never-inline')
Range range(int a, int b) => a < b ? (lo: a, hi: b) : (lo: b, hi: a);

@pragma('vm:never-inline')
(int, double) pair(int i) => (i, i / 2);

@pragma('vm:never-inline')
Object? opaque(Object? x) => x;

String kind(Object? x) => switch (x) {
      (int lo, hi: int hi) => 'mixed $lo $hi',
      (lo: int lo, hi: int hi) => 'range $lo..$hi',
      (lo: String lo, hi: _) => 'text $lo',
      (int a, int b) => 'ints $a $b',
      (int a, double b) => 'number $a $b',
      (_, _) => 'pair',
      (_, _, _) => 'three',
      (value: Box<num> b) => 'box $b',
      (value: _) => 'value',
      _ => 'other',
    };

bool isListOf<T>(Object? x) => x is ({List<T> items});

T generic<T>(Object? x) => x as T;

// The static type gives the shape: the fields are read by position.
int byStatic((int, {int b, int a}) r) {
  final (x, :a, :b) = r;
  return x * 100 + a * 10 + b + r.$1 + r.a + r.b;
}

String nullable(Range? r) => switch (r) { (:var hi, :var lo) => '$lo-$hi', null => 'none' };

({T first, List<T> all}) collect<T>(List<T> xs) => (first: xs.first, all: xs);

bool isCollect<T>(Object? x) => x is ({T first, List<T> all});

(String, {int? n}) optional(int i) => ('v$i', n: i.isEven ? i : null);

void main() async {
  var sum = 0;
  for (var i = 0; i < 20000; i++) {
    final (:lo, :hi) = range(i, 10000);
    final (a, b) = pair(i);
    sum += hi - lo + a + b.toInt();
  }
  print(sum);

  final values = <Object?>[
    (1, hi: 2), (lo: 1, hi: 2), (hi: 2, lo: 1), (lo: 'a', hi: null),
    (lo: 1.5, hi: 2), (1, 2), (1, 2.5), ('x', null), (1, 2, 3),
    (value: Box<int>(3)), (value: Box<String>('s')), (value: null), null, 7,
  ];
  for (final v in values) {
    print('${kind(v)} | $v | ${v.runtimeType}');
  }

  // The type comes from the values, not from the static type.
  final Object wide = opaque((lo: 1 as num, hi: 2.0 as num))!;
  print(wide.runtimeType);
  print([wide is Range, wide is ({num lo, num hi}), wide is ({int lo, double hi})]);
  print([wide is Record, wide is ({int lo}), wide is (int, int)]);
  print([isListOf<int>((items: <int>[1])), isListOf<num>((items: <int>[1])),
    isListOf<String>((items: <int>[1])), isListOf<int>((items: <num>[1]))]);
  // The same site with records of the same shape and other types, twice, so that a
  // stored answer would be used.
  for (var round = 0; round < 2; round++) {
    for (final Object? x in <Object?>[
      (lo: 1, hi: 2), (lo: 'a', hi: 'b'), (lo: 1, hi: 'b'), (lo: null, hi: 2)]) {
      print([x is Range, x is ({String lo, String hi}), x is ({Object? lo, int hi}),
        generic<({Object? lo, Object? hi})>(x) == x]);
    }
  }
  try {
    print(generic<Range>(opaque((lo: 1, hi: 'b'))));
  } on TypeError catch (e) {
    print(e.toString().split('\n').first);
  }
  print(range(1, 2).runtimeType == range(5, 3).runtimeType);
  print(range(1, 2).runtimeType == wide.runtimeType);
  print([range(1, 2) == range(2, 1), range(1, 2) == (lo: 1, hi: 3),
    range(1, 2).hashCode == range(2, 1).hashCode, {range(1, 2), range(2, 1)}.length]);
  print([identical(const (a: 1, b: [2]), const (b: [2], a: 1)),
    identical(const (a: <int>[]), const (a: <num>[]))]);
  print((nested: (x: 1, y: [1]), z: (2, k: 'k')).runtimeType);
  print([for (var i = 0; i < 3; i++) optional(i)]);
  print([for (var i = 0; i < 3; i++) optional(i).runtimeType]);
  print(<Range>[range(3, 1)].runtimeType);
  print([byStatic((1, a: 2, b: 3)), nullable(range(4, 2)), nullable(null)]);
  final ints = collect(<int>[1, 2]), objects = collect<Object>(<int>[1, 2]);
  print([ints.runtimeType, objects.runtimeType, ints.first, ints.all, ints == objects,
    ints == (first: 1, all: ints.all), ints.hashCode == objects.hashCode]);
  print([isCollect<int>(ints), isCollect<num>(ints), isCollect<String>(ints),
    isCollect<int>(objects), isCollect<Object>(objects)]);
  print([(a: 1, b: 2) == (b: 2, a: 1), (a: 1, b: 2) == (1, 2), (1, a: 2) == (a: 2, 1),
    (a: 1, b: 2.0) == (a: 1.0, b: 2), {(a: 1): 'x'}[(a: 1)]]);
  final (Object? d1, :Object? hi) = opaque((3, hi: null)) as (Object?, {Object? hi});
  print([d1, hi]);
  dynamic loose = opaque((lo: 5, hi: 6));
  print([loose.lo, loose.hi, loose.runtimeType, loose == range(5, 6)]);
  try {
    print(loose.other);
  } on NoSuchMethodError {
    print('no such member');
  }
  // The type survives a message.
  final sent = await Isolate.run(() => (lo: 1, hi: <String>['x'], box: Box<double>(1.5)));
  print('$sent ${(sent as Object) is ({Box<num> box, List<Object> hi, int lo})}');
  final port = ReceivePort();
  port.sendPort.send((lo: 1, hi: 2));
  final Object? back = await port.first;
  print([back is Range, back.runtimeType, back == (lo: 1, hi: 2)]);
}
