// The operations of a list that copy or fill a range: `addAll`, `setRange`, `setAll`,
// `insert`, `insertAll`, `removeAt`, `removeRange`, `replaceRange`, `fillRange`,
// `sublist` and `+`, for each storage of a list, over the same list and from one
// storage to another, and their errors.
import 'dart:collection';
import 'dart:typed_data';

String attempt(Object? Function() f) {
  try {
    return '${f()}';
  } on TypeError {
    return 'TypeError';
  } on ConcurrentModificationError {
    return 'ConcurrentModificationError';
  } catch (e) {
    return '${e.runtimeType}: $e';
  }
}

void operations<T>(List<T> Function(int) make, T other) {
  final five = make(5);
  final fixed = List<T>.of(five, growable: false);
  final constant = List<T>.unmodifiable(five);
  for (final source in <List<T>>[five, fixed, constant, UnmodifiableListView(five)]) {
    print([
      make(2)..addAll(source),
      make(8)..setRange(2, 6, source, 1),
      make(8)..setAll(3, source),
      make(3)..insertAll(1, source),
      make(6)..replaceRange(1, 4, source),
      make(6)..replaceRange(1, 6, source),
      List<T>.of(make(8), growable: false)..setRange(0, 5, source),
      List<T>.of(make(8), growable: false)..setAll(3, source),
      source + make(2),
      make(2) + source,
      source.sublist(1, 4),
      source.sublist(5),
    ]);
  }
  final l = make(6);
  l.setRange(0, 4, l, 2);
  print(l);
  l.setRange(2, 6, l);
  print(l);
  l.setRange(1, 5, l, 1);
  print(l);
  print([(l..insert(0, other)), (l..insert(3, other)), (l..insert(8, other))].last);
  print([l.removeAt(0), l.removeAt(2), l.removeAt(l.length - 1), l]);
  print([l..removeRange(1, 3), l..removeRange(0, 0), l..fillRange(1, 3, other)].last);
  final f = List<T>.of(make(6), growable: false);
  f.setRange(1, 6, f);
  print(f);
  f.fillRange(4, 6, other);
  print([f, f.sublist(2), f + f, f.runtimeType, (f + f).runtimeType, f.sublist(1).runtimeType]);
  (f + f).add(other);
  print(attempt(() => l..addAll(l)));
  for (final target in [make(4), List<T>.of(make(4), growable: false)]) {
    print(attempt(() => target.setRange(1, 9, five)));
    print(attempt(() => target.setRange(-1, 2, five)));
    print(attempt(() => target.setRange(3, 2, five)));
    print(attempt(() => target.setRange(0, 4, five, -1)));
    print(attempt(() => target.setRange(0, 4, five, 0x7fffffffffffffff)));
    print(attempt(() => target.setRange(2, 2, five, 9)));
    print(attempt(() => target.setAll(2, five)));
    print(attempt(() => target.fillRange(2, 7, other)));
    print(attempt(() => target.fillRange(2, 2, other)));
    print(attempt(() => target.sublist(2, 9)));
    print(attempt(() => (target as dynamic).setRange(0, 1, [#a])));
    print(attempt(() => (target as dynamic).fillRange(0, 1, #a)));
    print(attempt(() => (target as dynamic).addAll([#a])));
    print(attempt(() => (target as dynamic) + [#a]));
    print(target);
  }
  print(attempt(() => constant.setRange(0, 1, five)));
  print(attempt(() => constant.fillRange(0, 1, other)));
  print(attempt(() => make(3)..insertAll(7, five)));
  print(attempt(() => make(3)..removeRange(1, 7)));
}

class Loud extends ListBase<int> {
  final List<int> l;
  Loud(this.l);
  @override
  int get length => l.length;
  @override
  set length(int n) => l.length = n;
  @override
  int operator [](int i) {
    print('read $i');
    return l[i];
  }

  @override
  void operator []=(int i, int v) {
    print('write $i');
    l[i] = v;
  }
}

void main() {
  operations<int>((n) => [for (var i = 0; i < n; i++) i * 0x3fffffffffffff], -1);
  operations<double>((n) => [for (var i = 0; i < n; i++) i / 2], -0.0);
  operations<bool>((n) => [for (var i = 0; i < n; i++) i.isEven], true);
  operations<String>((n) => [for (var i = 0; i < n; i++) 'text $i'], 'other');
  operations<int?>((n) => [for (var i = 0; i < n; i++) i % 3 == 0 ? null : i], null);
  operations<num>((n) => [for (var i = 0; i < n; i++) i.isEven ? i : i / 2], 1 << 62);

  // From a list of a subtype, which has another storage.
  final numbers = <num>[0.5, 1, 1 << 62];
  final List<num> ints = <int>[7, 1 << 62], doubles = <double>[0.25];
  print([numbers + ints, numbers..addAll(ints), numbers..setAll(0, doubles), numbers.sublist(1)]);
  print(<Object?>[null, 'a']..addAll(ints)..setRange(0, 1, doubles)..insertAll(1, [true, false]));
  print(attempt(() => ints + doubles));
  print(attempt(() => ints..addAll(numbers)));
  print(attempt(() => ints..setRange(0, 1, numbers)));
  print(attempt(() => ints..fillRange(0, 1, 0.5)));
  print(attempt(() => ints..fillRange(0, 1)));
  print(ints);

  // From what is not a core list.
  final bytes = Uint8List.fromList([1, 2, 3]);
  print([<int>[9]..addAll(bytes), <int>[9, 9, 9]..setRange(0, 2, bytes, 1), <int>[9] + bytes]);
  print([<int>[9]..addAll({4, 5}), <int>[9, 9]..setRange(0, 2, {4, 5, 6}, 1), bytes..setRange(1, 3, [8, 7])]);
  print([1, 2]..addAll(Loud([3, 4])));
  Loud([1, 2, 3]).setRange(0, 2, [5, 6]);

  // References that only the copy holds, with a collector that runs meanwhile.
  var all = <List<int>>[];
  for (var i = 0; i < 2000; i++) {
    final next = [for (var k = 0; k < 3; k++) List.filled(k + 1, i)];
    all = i % 3 == 0 ? all + next : (all..insertAll(all.length ~/ 2, next));
    if (all.length > 300) all.removeRange(10, 200);
  }
  print([all.length, all.fold<int>(0, (s, l) => s + l.length * l.last)]);
}
