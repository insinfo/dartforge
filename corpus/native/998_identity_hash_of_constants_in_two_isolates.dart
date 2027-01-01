// A constant, the tear-off of a static function, its instantiation, a type and a symbol
// have the same identity hash in every isolate, whatever each one hashed before. Constants
// with other contents have other hashes.
import 'dart:isolate';

enum Color { red, green }

class Point {
  const Point(this.x);
  final int x;
}

void top() {}

T same<T>(T x) => x;

class C {
  static int s(int x) => x;
}

class G<T> {
  static T s<T>(T x) => x;
}

List<int> hashes() => [
      Color.green.hashCode,
      identityHashCode(Color.red),
      const Point(1).hashCode,
      identityHashCode(const [1, 2]),
      identityHashCode(const {'a': 1}),
      identityHashCode(const (1, 2)),
      top.hashCode,
      C.s.hashCode,
      identityHashCode(top),
      (int).hashCode,
      identityHashCode(Point),
      (#a).hashCode,
      identityHashCode(#a),
      'a'.hashCode,
      null.hashCode,
      (same<int>).hashCode,
      identityHashCode(same<int>),
      identityHashCode(G.s<int>),
      identityHashCode(G<int>.new),
      identityHashCode(List<int>),
      (List<int>).hashCode,
      identityHashCode((int, String)),
      identityHashCode(<int>[].runtimeType),
      true.hashCode,
    ];

const others = <Object>[
  <Object>[1.5],
  <Object>[2.5],
  <Object>[0x4000000000000001],
  <Object>[0x4000000000000002],
  <Object>[1],
  <Object>[1.0],
  <Object?>[null],
  <Object>[false],
  <Object>[0],
  <int>[1],
  <double>[1.5],
  {0x4000000000000001},
  {0x4000000000000002},
  {'a': 1.5},
  {'a': 2.5},
  (a: 1),
  (b: 1),
  (1.5, 2),
  (2.5, 2),
];

Future<void> main() async {
  final here = hashes(), there = await Isolate.run(() {
    for (var i = 0; i < 7; i++) {
      Object().hashCode;
    }
    return hashes();
  });
  print([for (var i = 0; i < here.length; i++) here[i] == there[i]]);
  print(top.hashCode == identityHashCode(top));
  print({for (final o in others) identityHashCode(o)}.length == others.length);
}
