// Searches in lists compare with `this[i] == element`: the element is on the left, and a user `==` runs once per
// element, in order.

import 'dart:collection';
import 'dart:typed_data';

final log = <String>[];

class Noisy {
  final int id;
  final void Function()? onCompare;
  Noisy(this.id, [this.onCompare]);
  @override
  bool operator ==(Object other) {
    log.add('$id==${other is Noisy ? other.id : other}');
    onCompare?.call();
    return other is Noisy && other.id == id;
  }

  @override
  int get hashCode => id;
}

/// Equal to everything, but only when it is on the left.
class Yes {
  @override
  bool operator ==(Object other) => true;
  @override
  int get hashCode => 0;
}

/// A list that answers from its own `[]` and `length`.
class Shifted extends ListBase<int> {
  final List<int> inner;
  int reads = 0;
  Shifted(this.inner);
  @override
  int get length => inner.length;
  @override
  set length(int n) => inner.length = n;
  @override
  int operator [](int i) {
    reads++;
    return inner[i] + 100;
  }

  @override
  void operator []=(int i, int v) => inner[i] = v - 100;
}

String attempt(Object? Function() body) {
  try {
    return '${body()}';
  } on ConcurrentModificationError {
    return 'ConcurrentModificationError';
  } on RangeError {
    return 'RangeError';
  } on StateError {
    return 'StateError';
  } on UnsupportedError {
    return 'UnsupportedError';
  } on TypeError {
    return 'TypeError';
  }
}

void show(String name, Object? Function() body) {
  log.clear();
  final answer = attempt(body);
  print('$name: $answer${log.isEmpty ? '' : ' [${log.join(' ')}]'}');
}

void numbers() {
  final values = <String, List<Object?>>{
    'int': <int>[1, 2, 3, 2],
    'int?': <int?>[1, null, 3, null],
    'double': <double>[1.5, double.nan, -0.0, 2.0, double.infinity],
    'num': <num>[1, 2.5, -0.0, 3],
    'Object?': <Object?>[1, 'a', null, 2.5, true, double.nan],
    'bool': <bool>[true, false],
    'String': <String>['a', 'bc', 'a'],
    'fixed int': List<int>.filled(3, 7),
    'fixed Object?': List<Object?>.filled(2, null),
    'unmodifiable': List<num>.unmodifiable([1, 2.5]),
    'const': const <Object?>[1, 'a', null, 2.5],
    'Int32List': Int32List.fromList([1, -2, 3]),
    'Uint8List': Uint8List.fromList([1, 254, 3]),
    'Float64List': Float64List.fromList([1.5, double.nan, -0.0, 2.0]),
    'Float32List': Float32List.fromList([0.5, 0.1]),
    'view': Uint8List.fromList([9, 1, 2, 3]).buffer.asUint8List(1, 2),
    'unmodifiable view': Uint8List.fromList([4, 5]).asUnmodifiableView(),
    'empty': <int>[],
  };
  final keys = <Object?>[
    1,
    1.0,
    2.5,
    0,
    0.0,
    -0.0,
    double.nan,
    null,
    true,
    'a',
    'b' 'c',
    254,
    -2,
    7,
    0.1,
    double.infinity,
    Yes()
  ];
  values.forEach((name, list) {
    final found = [
      for (var k = 0; k < keys.length; k++)
        if (list.contains(keys[k])) k
    ];
    print('$name contains $found');
  });
}

void positions() {
  final l = <int?>[5, null, 5, 7, null];
  for (final start in [-3, 0, 1, 3, 5, 9]) {
    show('indexOf 5 from $start', () => l.indexOf(5, start));
    show('indexOf null from $start', () => l.indexOf(null, start));
    show('lastIndexOf 5 from $start', () => l.lastIndexOf(5, start));
    show('lastIndexOf null from $start', () => l.lastIndexOf(null, start));
    show('indexWhere from $start', () => l.indexWhere((e) => e == 5, start));
  }
  final t = Int16List.fromList([5, 6, 5]);
  for (final start in [-1, 0, 1, 2, 3, 8]) {
    show('typed from $start', () => [t.indexOf(5, start), t.lastIndexOf(5, start), t.indexWhere((e) => e == 5, start)]);
  }
  final d = Float64List.fromList([double.nan, 0.0, -0.0]);
  show('typed double', () => [d.indexOf(double.nan), d.indexOf(-0.0), d.lastIndexOf(0.0)]);
}

void sides() {
  final yes = Yes();
  show('user on the left', () => [yes].contains(1));
  show('user on the right', () => <Object>[1, 'a', 2.5].contains(yes));
  show('null is identity', () => <Object?>[yes].contains(null));
  show('null element', () => <Object?>[null].contains(yes));
  show('order', () => [Noisy(1), Noisy(2), Noisy(3)].contains(Noisy(2)));
  show('indexOf order', () => [Noisy(1), Noisy(2)].indexOf(Noisy(9)));
  show('lastIndexOf order', () => [Noisy(1), Noisy(2)].lastIndexOf(Noisy(9)));
  show('remove order', () => [Noisy(1), Noisy(2), Noisy(3)].remove(Noisy(2)));
}

void ownLists() {
  final s = Shifted([1, 2, 3]);
  show(
      'own []',
      () => [
            s.contains(2),
            s.contains(102),
            s.indexOf(103),
            s.lastIndexOf(101),
            s.any((e) => e == 103),
            s.every((e) => e > 100)
          ]);
  print('reads ${s.reads}');
  final v = UnmodifiableListView<Object?>([1, null, 2.5]);
  show('view of a list', () => [v.contains(1.0), v.contains(null), v.indexOf(2.5), v.contains('1')]);
}

/// The same comparison in the program's own loops, by static type.
int countIn(List<Object?> l, Object? k) {
  var n = 0;
  for (var i = 0; i < l.length; i++) {
    if (l[i] == k) n++;
  }
  return n;
}

int countOf<E>(List<E> l, E k) {
  var n = 0;
  for (var i = 0; i < l.length; i++) {
    if (l[i] != k) n++;
  }
  return n;
}

void ownLoops() {
  print([
    countIn(<int>[1, 2, 1], 1),
    countIn(<int>[1, 2, 1], 1.0),
    countIn(<int>[1, 2, 1], 'a'),
    countIn(<int>[1, 2, 1], null),
    countIn(<double>[1.5, double.nan, 1.5], 1.5),
    countIn(<double>[1.5, double.nan], double.nan),
    countIn(<double>[2.0, 0.0], 2),
    countIn(<double>[2.0, 0.0], -0.0),
    countIn(<bool>[true, false], true),
    countIn(<Object?>[null, 1, Yes()], null),
    countIn(<Object?>[null, 1, Yes()], 1),
    countIn(Shifted([1, 2]), 101),
    countIn(Uint8List.fromList([3, 3]), 3),
  ]);
  print([
    countOf<int>([1, 2], 1),
    countOf<num>([1, 2.5], 1.0),
    countOf<int?>([null, 1], null),
    countOf<String>(['a', 'b'], 'a')
  ]);
}

void main() {
  numbers();
  positions();
  sides();
  ownLists();
  ownLoops();
}
