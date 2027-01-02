import 'dart:async';

class J<T> {}

class S<T> implements J<List<T>> {
  const S();
  bool has(Object? o) => o is T;
}

class Pair<A, B> {
  const Pair();
  Type get first => A;
  Type get second => B;
}

class P extends S<int> {}

class Q<A> extends Pair<A, int> {}

class K extends S<int> {
  const K();
}

class W extends P {}

final kept = <Object>[
  P(),
  W(),
  Q<num>(),
  const K(),
  (P(), 1),
  (a: P(), b: 2),
  (a: (P(), 3))
];

bool same(Object? a, Object? b) => identical(a, b);

String of(Object o) {
  final t = [
    o is S<int>,
    o is S<String>,
    o is S<bool>,
    o is J<List<int>>,
    o is J<List<String>>,
    o is S && o.has(1),
    o is S && o.has('a'),
    o is (S<int>, int),
    o is ({S<int> a, int b}),
    o is ({(S<int>, int) a}),
  ].map((b) => b ? 't' : 'f').join();
  return o is Pair ? '$t ${o.first} ${o.second}' : t;
}

void main() {
  print('main');
  kept.map(of).join();
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() {
  final types =
      '${kept[0].runtimeType == P().runtimeType} ${kept[0].runtimeType}';
  print(
      'v1 ${kept.map(of).join('; ')}; ${of(P())}; $types ${kept[2].runtimeType == Q<num>().runtimeType} ${same(kept[3], const K())}');
}
