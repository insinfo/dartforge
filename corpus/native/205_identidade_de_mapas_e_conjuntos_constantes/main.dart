// Um mapa ou conjunto constante é o mesmo objeto que outro de mesmo tipo e
// mesmas entradas na mesma ordem, qualquer que seja o construtor, a escrita ou a
// biblioteca que cria cada entrada.
import 'other.dart' as o;
import 'shapes.dart';

const m1 = {'a': C.k(1)};
const Map<String, Object> wide = {'a': C.k(1)};
const empty = <int, int>{};

class Holder {
  final Map<Object, Object> m;
  final Set<Object> s;
  const Holder(this.m, [this.s = const {C(1)}]);
  const Holder.a() : m = const {'x': C.k(1)}, s = const {C(1)};
}

T same<T>(T x) => x;

// Condições que o compilador só conhece pela avaliação.
const bool yes = 1 > 0;
const set1 = {if (1 > 0) C(1)};
const list1 = [if (1 > 0) C(1)];
const map1 = {if (1 > 0) 'a': C(1)};
const spread1 = {...{if (1 > 0) C(1)}};
const several = {if ('a' == 'a' && yes) C(1), if (!(2 < 1)) C(2)};
const nested = [
  [if (1 > 0) 1],
];

void change(void Function() f) {
  try {
    f();
    print('changed');
  } on UnsupportedError {
    print('constant');
  }
}

void main() {
  print([identical(m1, const {'a': C(10)}), identical(m1, o.closure())]);
  print([identical(m1, const {'a': C(1)}), identical(m1, const {'b': C(10)})]);
  print([identical(m1, wide), identical(wide, const <String, Object>{'a': C(10)})]);
  print([identical(m1, {'a': const C(10)}), identical(empty, const <int, int>{})]);
  print(identical(empty, const <int, num>{}));

  print(identical(const {C.k(1), C(2)}, const {C(10), C(2)}));
  print(identical(const {C.k(1), C(2)}, const {C(2), C(10)}));
  print(identical(const {'a': 1, 'b': 2}, const {'b': 2, 'a': 1}));
  print(identical(const {C.k(1): 1}, const {C(10): 1}));
  print(identical(const <Object>{C(1)}, const {C(1)}));

  print(identical(const {'a': E.k(1)}, const {'a': E(10)}));
  print(identical(const {E(1), E.k(1), Same(1)}, const {E(1), E(10), Same(1)}));
  print(identical(o.map, const {E(1): H<num>.k(2), 'k': C(30)}));
  print(identical(o.map, const {E(1): H<int>(2), 'k': C(30)}));
  print(identical(o.set, const {C.k(1), E(10)}));

  print(identical(const [m1], const [{'a': C(10)}]));
  print(identical(const {'m': m1}, const {'m': {'a': C(10)}}));
  print(identical(const {...m1, 'b': 2}, const {'a': C(10), 'b': 2}));
  print(identical(const {if (1 > 0) C.k(1)}, const {C(10)}));
  print(identical(const {'a': 'x' 'y'}, const {'a': 'xy'}));
  print(identical(const {1: 1.0, 2: true}, const {1: 1.0, 2: true}));
  print(identical(const (m1, 1), const ({'a': C(10)}, 1)));

  print(identical(const Holder({'x': C(10)}), const Holder.a()));
  print(identical(const Holder.a().s, const {C(1)}));
  // O índice criado na primeira busca não muda a identidade.
  print([m1['a'] == const C(10), m1.containsKey('b'), o.set.contains(const C(10))]);
  print([identical(m1, same(const {'a': C(10)})), identical(o.set, const {C(10), E(10)})]);

  // As criações de aplicações sobre aplicações.
  const deep = Deep.k(1);
  print([deep.runtimeType, identical(deep, const Deep(10)), identical(deep, const E(10))]);
  print(switch (m1 as Object) { const {'a': C(10)} => 'const', _ => 'other' });

  print([identical(set1, const {C(1)}), identical(list1, const [C(1)])]);
  print([identical(map1, const {'a': C(1)}), identical(spread1, const {C(1)})]);
  print([identical(several, const {C(1), C(2)}), identical(nested, const [[1]])]);
  change(() => set1.add(const C(3)));
  change(() => list1.add(const C(3)));
  change(() => map1['b'] = const C(3));
  change(() => nested[0].add(1));
  print([set1.runtimeType, list1.runtimeType, map1.runtimeType]);
  final built = [for (var i = 0; i < 2; i++) const {if (1 > 0) 5}];
  print(identical(built[0], built[1]));
}
