// Writes of references into lists (#449): which lists take the value, and which refuse it.
import 'dart:async';
import 'dart:collection';
import 'dart:typed_data';

class Animal {
  const Animal(this.name);
  final String name;
  @override
  String toString() => name;
}

class Cat extends Animal {
  const Cat(super.name);
}

/// Shows functions of a narrower parameter through a wider type argument (#391).
class Taker<T> {
  Taker(this.take);
  final void Function(T) take;
  void Function(T) operator [](int i) => take;
  void Function(T) operator +(int i) => take;
}

class Pair<A, B> {
  Pair(this.a, this.b);
  final A a;
  final B b;
  @override
  String toString() => '$a+$b';
}

extension type Id(Object value) {}

/// A list shown as one of a wider element.
extension type Wide(List<Cat> cats) implements List<Animal> {}

extension type WideOf<T extends Object>(List<T> items) implements List<Object> {}

/// A list of the program: every write is seen.
class Logged<E> extends ListBase<E> {
  Logged(this.inner);
  final List<E> inner;
  final log = <String>[];
  @override
  int get length => inner.length;
  @override
  set length(int n) => inner.length = n;
  @override
  E operator [](int i) => inner[i];
  @override
  void operator []=(int i, E v) {
    log.add('$i=$v');
    inner[i] = v;
  }
}

String attempt(void Function() f) {
  try {
    f();
    return 'ok';
  } catch (e) {
    return '${e.runtimeType} $e'.split('\n').first;
  }
}

// One site each, called with lists of many types, in an order that changes.
void animal(List<Animal> a, int i, Animal v) => a[i] = v;
void maybe(List<Animal?> a, int i, Animal? v) => a[i] = v;
void object(List<Object> a, int i, Object v) => a[i] = v;
void any(List<dynamic> a, int i, dynamic v) => a[i] = v;
void nullable(List<Object?> a, int i, Object? v) => a[i] = v;
void number(List<num> a, int i, num v) => a[i] = v;
void text(List<String> a, int i, dynamic v) => a[i] = v;
void function(List<Object? Function(int)> a, int i, Object? Function(int) v) => a[i] = v;
void nested(List<List<Object?>> a, int i, List<Object?> v) => a[i] = v;
void generic<T>(List<T> a, int i, T v) => a[i] = v;
void wrapped<T>(List<List<T>> a, int i, List<T> v) => a[i] = v;
void later<T>(List<FutureOr<T>> a, int i, FutureOr<T> v) => a[i] = v;
void id(List<Id> a, int i, Id v) => a[i] = v;
void record(List<(int, Object)> a, int i, (int, Object) v) => a[i] = v;

class Store<T> {
  Store(this.items);
  List<T> items;
  void put(int i, T v) => items[i] = v;
  void fill(T v) {
    for (var i = 0; i < items.length; i++) {
      items[i] = v;
    }
  }

  void reverse() {
    for (var i = 0, j = items.length - 1; i < j; i++, j--) {
      final t = items[i];
      items[i] = items[j];
      items[j] = t;
    }
  }
}

final order = <String>[];
T say<T>(String s, T v) {
  order.add(s);
  return v;
}

/// Old lists that take young values, through collections of the young ones.
int kept() {
  final old = List<Object?>.filled(3000, null), grown = <List<int>>[];
  for (var i = 0; i < 3000; i++) {
    grown.add(const []);
  }
  var garbage = 0;
  for (var round = 0; round < 40; round++) {
    for (var i = 0; i < old.length; i++) {
      old[i] = [round, i];
    }
    for (var i = round; i < grown.length; i += 7) {
      grown[i] = List<int>.filled(3, i + round);
    }
    for (var k = 0; k < 20000; k++) {
      garbage += [k, '$k'].length;
    }
  }
  var sum = garbage;
  for (var i = 0; i < old.length; i++) {
    sum += (old[i] as List<int>)[1];
    for (final x in grown[i]) sum += x;
  }
  return sum;
}

void main() {
  const tom = Cat('tom'), rex = Animal('rex');
  final lists = <List<Animal?>>[
    List<Animal>.filled(2, rex),
    <Cat>[tom, tom],
    [rex, rex],
    <Animal?>[null, rex],
    const <Cat>[tom, tom],
    List<Cat>.unmodifiable([tom, tom]),
    UnmodifiableListView([rex, rex]),
    Logged<Cat>([tom, tom]),
    List<Cat>.filled(2, tom),
  ];
  for (var round = 0; round < 2; round++) {
    for (final l in lists) {
      print('${[
        if (l is List<Animal>) ...[attempt(() => animal(l, 0, tom)), attempt(() => animal(l, 1, rex))],
        attempt(() => maybe(l, 0, tom)),
        attempt(() => maybe(l, 1, null)),
        attempt(() => maybe(l, 2, tom)),
        attempt(() => maybe(l, -1, rex)),
        attempt(() => nullable(l, 0, 7)),
        attempt(() => any(l, 1, 'x')),
        attempt(() => generic<Animal?>(l, 0, rex)),
      ].join('; ')} $l');
      if (l is Logged) print((l as Logged).log);
    }
  }

  final many = <List<Object?>>[
    <dynamic>[0, 0], [0, 'a'], <int>[1, 2], <double>[1, 2], <bool>[true, false], <num>[1, 2.5], <Object?>[null, 1], //
    <Object>['a', 1], List<dynamic>.filled(2, 0), <String>['a', 'b'], Uint8List(2), <Never>[], 'a b'.split(' '), //
    [for (var i = 0; i < 2; i++) <int>[i]], <Comparable<Object>>['a', 'b'], <FutureOr<int>>[1, 2], <Null>[null, null],
  ];
  final values = <Object?>[1, 2.5, 'x', true, null, 0x7fffffffffffffff, [1], <Object>[1]];
  for (final l in many) {
    final out = StringBuffer();
    for (final v in values) {
      out
        ..write(attempt(() => any(l, 0, v)))
        ..write(l is List<Object> && v != null ? '|${attempt(() => object(l, 1, v))}' : '')
        ..write(l is List<num> && v is num ? '|${attempt(() => number(l, 1, v))}' : '')
        ..write('|${attempt(() => nullable(l, 1, v))}|${attempt(() => generic<Object?>(l, 0, v))}')
        ..write(' $l; ');
    }
    print(out);
  }

  final words = ['a', 'b'];
  print('${attempt(() => text(words, 0, 'c'))} ${attempt(() => text(words, 0, 1))} ${attempt(() => text(words, 1, null))} $words');
  final calls = [(int x) => x, (num x) => 'n$x'], exact = <int Function(num)>[(x) => 1];
  function(calls, 0, (x) => 'f$x');
  print('${calls[0](1)} ${attempt(() => function(exact, 0, (x) => 2))} ${attempt(() => function(exact, 0, (num x) => 3))} ${exact[0](1)}');
  final inner = <List<Object?>>[[]], ints = <List<int>>[[]];
  print('${attempt(() => nested(inner, 0, [1]))} ${attempt(() => nested(ints, 0, [1]))} ${attempt(() => nested(ints, 0, <int>[1]))} $inner $ints');
  print('${attempt(() => wrapped<num>(ints, 0, <num>[1]))} ${attempt(() => wrapped<int>(ints, 0, [2]))} $ints');
  final soon = <FutureOr<num>>[1], sure = <int>[1];
  print('${attempt(() => later<num>(soon, 0, 2.5))} ${attempt(() => later<num>(sure, 0, 2.5))} ${attempt(() => later<num>(sure, 0, 3))} $soon $sure');
  final ids = <Id>[Id(1)];
  id(ids, 0, Id('two'));
  final records = <(int, Object)>[(1, 2)], narrow = <(int, int)>[(1, 2)];
  print('${ids.single.value} ${attempt(() => record(records, 0, (3, 'x')))} ${attempt(() => record(narrow, 0, (3, 'x')))} ${attempt(() => record(narrow, 0, (3, 4)))} $records $narrow');
  final pairs = <Pair<Object, Object>>[Pair(1, 2)], strict = <Pair<int, String>>[Pair(1, 'a')];
  print('${attempt(() => object(pairs, 0, Pair<int, int>(3, 4)))} ${attempt(() => generic<Pair<Object, Object>>(strict, 0, Pair<int, int>(3, 4)))} ${attempt(() => generic<Pair<Object, Object>>(strict, 0, Pair<int, String>(5, 'b')))} $pairs $strict');

  final wide = Wide([tom, tom]), wideOf = WideOf<String>(['a', 'b']);
  print('${attempt(() => wide[0] = const Cat('kit'))} ${attempt(() => wide[1] = rex)} ${attempt(() => wideOf[0] = 'c')} ${attempt(() => wideOf[1] = 1)} $wide $wideOf');
  final store = Store<Animal>(<Cat>[tom, const Cat('kit'), tom]);
  print('${attempt(() => store.put(0, rex))} ${attempt(() => store.fill(rex))} ${attempt(store.reverse)} ${store.items}');
  store.items = [rex, tom, const Cat('kit')];
  print('${attempt(store.reverse)} ${attempt(() => store.put(3, tom))} ${store.items} ${attempt(() => store.fill(tom))} ${store.items}');

  // The list, the index and the value run first; then the write finds the list of then.
  final short = <Object?>[1, 2, 3];
  print(attempt(() => say('list', short)[say('index', 2)] = say('value', () {
        short.length = 1;
        return 9;
      }())));
  print('$short $order');
  Object? grows(List<Object?> l) {
    l.addAll(List.filled(50, null));
    return 'late';
  }

  final growing = <Object?>[0];
  growing[0] = grows(growing);
  growing[40] = growing;
  print('${growing[0]} ${identical(growing[40], growing)} ${growing.length}');

  // The read refuses the value, before the list sees it.
  final Taker<Object> taker = Taker<int>((_) {});
  void takesAll(Object x) {}
  final takers = <void Function(Object)>[takesAll];
  print('${attempt(() => takers[0] = taker.take)} ${attempt(() => takers[0] = taker[0])} ${attempt(() => takers[0] = taker + 1)} ${attempt(() => takers.add(taker[0]))} ${takers.length} ${takers[0] == takesAll}');
  print(kept());
}
