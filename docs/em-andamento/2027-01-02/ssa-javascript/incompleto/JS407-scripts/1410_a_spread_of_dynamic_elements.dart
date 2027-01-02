// `...e` whose elements are `dynamic`, with `e` of a type that says so: each element, key
// and value is converted to the type of the literal when it is added, also when nothing
// uses the literal.
import 'dart:async';
import 'dart:collection';

class Dynamics extends ListBase<dynamic> {
  final List<dynamic> of;
  Dynamics(this.of);
  int get length => of.length;
  set length(int n) => of.length = n;
  dynamic operator [](int i) => of[i];
  void operator []=(int i, dynamic v) => of[i] = v;
}

class Pair<A, B> extends MapBase<B, A> {
  final Map<B, A> of;
  Pair(this.of);
  A? operator [](Object? k) => of[k];
  void operator []=(B k, A v) => of[k] = v;
  Iterable<B> get keys => of.keys;
  A? remove(Object? k) => of.remove(k);
  void clear() => of.clear();
}

/// The entries tell how the map was read.
class Told extends MapBase<dynamic, dynamic> {
  Iterable<MapEntry<dynamic, dynamic>> get entries => [const MapEntry('entries', 1)];
  void forEach(void Function(dynamic, dynamic) f) => f('forEach', 2);
  dynamic operator [](Object? k) => 3;
  void operator []=(dynamic k, dynamic v) {}
  Iterable<dynamic> get keys => ['keys'];
  dynamic remove(Object? k) => null;
  void clear() {}
}

Iterable<dynamic> counted(List<dynamic> l) sync* {
  for (final x in l) {
    print('gives $x');
    yield x;
  }
}

/// What the type shows is `dynamic`, and the representation is not.
extension type Loose(List<Object?> l) implements Iterable<dynamic> {}
extension type LooseMap(Map<Object?, Object?> m) implements Map<dynamic, dynamic> {}
extension type LooseStream(Stream<Object?> s) implements Stream<dynamic> {}
extension type Under(Loose l) implements Loose {}
extension type Generic<T>(List<T> l) implements Iterable<T> {}
extension type Firm(List<dynamic> l) implements Iterable<Object?> {}
extension type Box(Object? o) {}

const List<dynamic> one = [1];
const List<dynamic> two = one;
const List<int> direct = <int>[...one], other = <int>[...two];
const Map<dynamic, dynamic> pair = {1: 2};
const Map<dynamic, dynamic> samePair = pair;
const Map<int, int> pairs = <int, int>{...samePair};

String top = '';

void attempt(String name, Object? Function() body) {
  try {
    print('$name ${body()}');
  } on TypeError {
    print('$name TypeError');
  }
}

List<E> typed<E>(List<dynamic> l) => <E>[...l];
List<int> bounded<S extends List<dynamic>>(S l) => <int>[...l];
List<int> promoted<S>(S l) => l is List<dynamic> ? <int>[...l] : [];

void main() async {
  final List<dynamic> good = [1, 2], bad = [1, 'a'], none = [1, null];
  final List<dynamic>? absent = good.isEmpty ? good : null;
  for (final l in [good, bad, none]) {
    attempt('list', () => <int>[...l]);
    attempt('after an element', () => <int>[0, ...l, 3]);
    attempt('nullable', () => <int?>[...l]);
    attempt('num', () => <num>[...l]);
    attempt('Object', () => <Object>[...l]);
    attempt('Object?', () => <Object?>[...l]);
    attempt('dynamic', () => <dynamic>[...l]);
    attempt('set', () => <int>{...l});
    attempt('iterable', () => <int>[...l.map((x) => x)]);
    attempt(
        'of a set',
        () => <int>[
              ...<dynamic>{...l}
            ]);
    attempt('of a class', () => <int>[...Dynamics(l)]);
    attempt(
        'of a literal',
        () => <int>[
              ...<dynamic>[l[0], l[1]]
            ]);
    attempt('in an if', () => <int>[if (l.length == 2) ...l else 7]);
    attempt('in a for', () => <int>[for (var i = 0; i < 2; i++) ...l]);
    attempt(
        'in a spread',
        () => <int>[
              ...<int>[...l]
            ]);
    attempt('type variable', () => typed<int>(l));
    attempt('bounded', () => bounded<List<dynamic>>(l));
    attempt('promoted', () => promoted<Object>(l));
    attempt('inferred', () {
      final List<int> r = [...l];
      return r;
    });
    attempt('unused', () {
      <int>[...l];
      <int>{1, ...l};
      return 'done';
    });
    attempt('the length', () => <int>[0, ...l].length);
    attempt('bool', () => <bool>[...l]);
    attempt('double', () => <double>[...l]);
    attempt('String', () => <String>[...l]);
  }
  attempt(
      'double with null',
      () => <double>[
            ...<dynamic>[1.5, null]
          ]);
  attempt(
      'bool with null',
      () => <bool>[
            ...<dynamic>[true, null]
          ]);
  attempt('absent', () => <int>[1, ...?absent]);
  attempt('absent set', () => <int>{1, ...?absent});
  attempt(
      'in order',
      () => <int>[
            ...counted([1, 'a', 2])
          ]);
  final Map<dynamic, dynamic> both = {'a': 1, 'b': 'c'};
  final Map<String, dynamic> values = {'a': 1, 'b': 'c'};
  final Map<dynamic, int> keys = {'a': 1, 2: 3};
  attempt('map', () => <String, int>{...both});
  attempt('map keys', () => <int, Object>{...both});
  attempt('map that fits', () => <String, Object>{...both});
  attempt('map of values', () => <String, int>{...values});
  attempt('map of values that fit', () => <String, Object>{...values});
  attempt('map of keys', () => <String, int>{...keys});
  attempt('map of keys that fit', () => <Object, int>{...keys});
  attempt(
      'map null',
      () => <int, int>{
            ...<dynamic, dynamic>{null: 1}
          });
  attempt(
      'map null value',
      () => <int, int>{
            ...<dynamic, dynamic>{1: null}
          });
  attempt(
      'map of a class',
      () => <int, String>{
            ...Pair<dynamic, int>({1: 2})
          });
  attempt(
      'map of a class 2',
      () => <int, String>{
            ...Pair<String, dynamic>({'a': 'b'})
          });
  attempt(
      'map of a class 3',
      () => <int, String>{
            ...Pair<String, dynamic>({1: 'b'})
          });
  attempt('map unused', () {
    <int, int>{...both};
    return 'done';
  });
  attempt('map nullable', () {
    final Map<dynamic, dynamic>? m = good.isEmpty ? null : both;
    return <String, int>{'z': 1, ...?m};
  });
  final Map<dynamic, dynamic> told = Told();
  attempt('map read', () => <String, int>{...told, ...Told()});
  attempt('map added', () => <dynamic, dynamic>{...told});
  for (final l in [
    <Object?>[1],
    <Object?>['a'],
    <Object?>[null]
  ]) {
    attempt('shown', () => <int>[...Loose(l)]);
    attempt('shown set', () => <int>{...Loose(l)});
    attempt('shown under', () => <int>[...Under(Loose(l))]);
    attempt('shown generic', () => <int>[...Generic<dynamic>(<dynamic>[...l])]);
    attempt('shown String', () => <String>[...Loose(l)]);
    attempt('shown to anything', () => <Object?>[...Firm(l)]);
    attempt('shown key', () => <int, Object?>{...LooseMap({l[0]: 1})});
    attempt('shown value', () => <int, int>{...LooseMap({1: l[0]})});
    attempt('for', () {
      final of = <String>[];
      for (String x in Loose(l)) of.add(x);
      return of;
    });
    attempt('for of a variable', () {
      String x = '';
      for (x in Loose(l)) {}
      return x;
    });
    attempt('for of a variable of the library', () {
      for (top in Under(Loose(l))) {}
      return top;
    });
    attempt('for in a literal', () => <String>[for (String x in Loose(l)) x]);
    try {
      await for (String x in LooseStream(Stream.value(l[0]))) print(x);
    } on TypeError {
      print('await for TypeError');
    }
    try {
      String x = '';
      await for (x in LooseStream(Stream.value(l[0]))) print(x);
    } on TypeError {
      print('await for of a variable TypeError');
    }
  }
  attempt('map to FutureOr', () => <dynamic, FutureOr<dynamic>>{...told});
  attempt('map to FutureOr 2', () => <FutureOr<FutureOr<Object>>?, Object?>{...told});
  attempt('map to FutureOr 3', () => <FutureOr<FutureOr<Object>?>, Object?>{...told});
  attempt('map to FutureOr of Object', () => <FutureOr<FutureOr<Object>>, Object?>{...told});
  attempt('map to an extension type', () => <Box, Object?>{...told});
  attempt('cascade', () => <Box>[...<Box>[Box(1)]]..add(Box('b')));
  print([direct, other, pairs, identical(direct, other)]);
}
