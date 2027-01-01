// Operations that lengthen a list while code of the program runs (the elements come from
// a class of the program): every position the program can read has an element. An
// insertAll that fails leaves the list as it was; an addAll keeps what it had read.
import 'dart:collection';
import 'dart:typed_data';

class Point {
  final int x;
  Point(this.x);
  @override
  String toString() => 'P$x';
}

/// A list of the program that fails, or runs [onRead], at one position.
class Source<E> extends ListBase<E> {
  final List<E> elements;
  final int at;
  final void Function() onRead;
  Source(this.elements, this.at, this.onRead);
  @override
  int get length => elements.length;
  @override
  set length(int n) => elements.length = n;
  @override
  E operator [](int i) {
    if (i == at) onRead();
    return elements[i];
  }

  @override
  void operator []=(int i, E v) => elements[i] = v;
}

/// The same as a set and as an iterable with a length.
class Members<E> extends SetBase<E> {
  final List<E> elements;
  final int at;
  final void Function() onRead;
  Members(this.elements, this.at, this.onRead);
  @override
  int get length => elements.length;
  @override
  Iterator<E> get iterator => Steps<E>(elements, at, onRead);
  @override
  bool add(E e) => throw UnsupportedError('add');
  @override
  bool contains(Object? e) => elements.contains(e);
  @override
  E? lookup(Object? e) => null;
  @override
  bool remove(Object? e) => throw UnsupportedError('remove');
  @override
  Set<E> toSet() => {...elements};
}

/// An iterator that runs [onRead] when `current` is read at one position.
class Steps<E> implements Iterator<E> {
  final List<E> elements;
  final int at;
  final void Function() onRead;
  int position = -1;
  Steps(this.elements, this.at, this.onRead);
  @override
  bool moveNext() => ++position < elements.length;
  @override
  E get current {
    if (position == at) onRead();
    return elements[position];
  }
}

class Lazy<E> extends Iterable<E> {
  final List<E> elements;
  final int at;
  final void Function() onRead;
  Lazy(this.elements, this.at, this.onRead);
  @override
  Iterator<E> get iterator => Steps<E>(elements, at, onRead);
}

/// An iterator that runs [onMove] in the call of `moveNext` number [at].
class Moves<E> extends Iterable<E> implements Iterator<E> {
  final List<E> elements;
  final int at;
  final void Function() onMove;
  int position = -1;
  Moves(this.elements, this.at, this.onMove);
  @override
  Iterator<E> get iterator => this;
  @override
  bool moveNext() {
    if (++position == at) onMove();
    return position < elements.length;
  }

  @override
  E get current => elements[position];
}

@pragma('vm:never-inline')
T read<T>(List<T> list, int i) => list[i];

/// Every element of [list], each checked against its type.
String show<T>(List<T> list) {
  final out = <String>[];
  for (var i = 0; i < list.length; i++) {
    final Object? e = read<T>(list, i);
    out.add(e is T ? '$e' : 'NOT AN ELEMENT');
  }
  return '${list.length} $out';
}

String outcome(void Function() f) {
  try {
    f();
    return 'done';
  } on StateError catch (e) {
    return 'StateError ${e.message}';
  } on ConcurrentModificationError {
    return 'ConcurrentModificationError';
  } on RangeError {
    return 'RangeError';
  } on UnsupportedError {
    return 'UnsupportedError';
  } on TypeError {
    return 'TypeError';
  }
}

Never fail() => throw StateError('stop');

void failures<T>(List<T> base, List<T> more) {
  final last = more.length - 1;
  for (final at in [0, 1, last]) {
    for (final index in [0, 1, base.length]) {
      for (final source in <Iterable<T>>[
        Source<T>([...more], at, fail),
        Members<T>([...more], at, fail),
        Lazy<T>([...more], at, fail),
        Source<T>([...more], at, fail).getRange(0, more.length),
        Source<T>([...more], at, fail).reversed,
        UnmodifiableListView<T>(Source<T>([...more], at, fail)),
      ]) {
        final list = [...base];
        final how = outcome(() => list.insertAll(index, source));
        if (how != 'StateError stop' || show(list) != show(base)) {
          print('insertAll $at $index ${source.runtimeType}: $how ${show(list)}');
        }
      }
    }
    // addAll keeps what it had read before the failure.
    final list = [...base]..length;
    print(outcome(() => list.addAll(Members<T>([...more], at, fail))));
    print(show(list));
    for (final f in <void Function(List<T>)>[
      (l) => l.setAll(0, Source<T>([...more], at, fail)),
      (l) => l.setRange(0, 2, Source<T>([...more], at, fail)),
      (l) => l.replaceRange(1, 2, Source<T>([...more], at, fail)),
      (l) => l.replaceRange(0, 1, Members<T>([...more], at, fail)),
      (l) => l.addAll(Lazy<T>([...more], at, fail)),
      (l) => l.replaceRange(1, l.length, Lazy<T>([...more], at, fail)),
    ]) {
      final list = [...base];
      print('${outcome(() => f(list))} ${show(list)}');
    }
  }
}

/// The program reads and changes the list while the elements come.
void during<T>(List<T> base, List<T> more, T extra) {
  final actions = <String, void Function(List<T>)>{
    'read': (l) => print('  sees ${show(l)}'),
    'add': (l) => l.add(extra),
    'clear': (l) => l.clear(),
    'removeLast': (l) => l.removeLast(),
    'refill': (l) {
      final n = l.length;
      l.clear();
      for (var i = 0; i < n; i++) {
        l.add(extra);
      }
    },
  };
  for (final MapEntry(key: name, value: act) in actions.entries) {
    for (final at in [0, 1]) {
      late List<T> list;
      void run() => act(list);
      for (final (kind, f) in <(String, void Function(List<T>))>[
        ('insertAll list', (l) => l.insertAll(1, Source<T>([...more], at, run))),
        ('insertAll set', (l) => l.insertAll(1, Members<T>([...more], at, run))),
        ('insertAll lazy', (l) => l.insertAll(1, Lazy<T>([...more], at, run))),
        ('addAll set', (l) => l.addAll(Members<T>([...more], at, run))),
        ('addAll lazy', (l) => l.addAll(Lazy<T>([...more], at, run))),
        ('addAll moves', (l) => l.addAll(Moves<T>([...more], at, run))),
      ]) {
        list = [...base];
        final how = outcome(() => f(list));
        print('$name $at $kind: $how ${show(list)}');
      }
    }
  }
}

/// A set whose length is not the number of its elements.
class Miscounted<E> extends Members<E> {
  final int claimed;
  Miscounted(List<E> elements, this.claimed) : super(elements, -1, () {});
  @override
  int get length => claimed;
}

void miscounted<T>(List<T> base, List<T> more) {
  for (final claimed in [0, 1, more.length + 1, more.length + 5]) {
    final source = Miscounted<T>(more, claimed);
    for (final f in <void Function(List<T>)>[
      (l) => l.insertAll(1, source),
      (l) => l.insertAll(l.length, source),
      (l) => l.addAll(source),
      (l) => l.replaceRange(0, 1, source),
    ]) {
      final list = [...base];
      print('$claimed ${outcome(() => f(list))} ${show(list)}');
    }
  }
}

/// The elements of the list itself, straight and through its views.
void itself<T>(List<T> base) {
  final n = base.length;
  for (final MapEntry(key: name, value: view)
      in <String, Iterable<T> Function(List<T>)>{
    'list': (l) => l,
    'getRange': (l) => l.getRange(1, n),
    'sublist': (l) => l.sublist(1, n),
    'reversed': (l) => l.reversed,
    'skip': (l) => l.skip(1),
    'take': (l) => l.take(2),
    'map': (l) => l.map((e) => e),
    'where': (l) => l.where((e) => true),
    'view': (l) => UnmodifiableListView<T>(l),
    'cast': (l) => l.cast<T>(),
    'followedBy': (l) => l.followedBy(l),
  }.entries) {
    final out = <String>[];
    for (final index in [0, 1, n]) {
      final list = [...base];
      final how = outcome(() => list.insertAll(index, view(list)));
      out.add('$how ${show(list)}');
    }
    print('$name: ${out.join(' | ')}');
  }
  final list = [...base];
  print('addAll: ${outcome(() => list.addAll(list))} ${show(list)}');
  print(outcome(() => list.addAll(list.reversed)));
  print(show(list));
}

/// Lists of every class of the library, at each end and in the middle.
void sources<T>(List<T> base, List<Iterable<T>> all) {
  for (final source in all) {
    for (final index in [0, 1, base.length]) {
      final a = [...base]..insertAll(index, source);
      final b = [...base]..addAll(source);
      print('${show(a)} ${show(b)}');
    }
  }
}

void lengths<T>(List<T> base) {
  final list = [...base];
  final List<T?> open = list;
  print('${outcome(() => list.length = 9)} ${show(list)}');
  print('${outcome(() => open.length = 9)} ${show(list)}');
  print('${outcome(() => list.fillRange(0, 1))} ${show(list)}');
  print(outcome(() => List<T>.generate(3, (i) => i == 1 ? fail() : base[0])));
  print(outcome(() => List<T>.from(Lazy<T>(base, 1, fail))));
  print(outcome(() => List<T>.of(Members<T>(base, 1, fail), growable: false)));
  print(outcome(() => <T>[...base, ...Members<T>(base, 1, fail)]));
}

void main() {
  final points = [for (var i = 0; i < 9; i++) Point(i)];
  final tests = <void Function()>[
    () => failures<int>([1, 2, 3], [7, 8, 9, 10, 11]),
    () => failures<double>([1.5, 2.5, 3.5], [7.5, 8.5, 9.5, 10.5]),
    () => failures<String>(['a', 'b', 'c'], ['v', 'w', 'x', 'y', 'z']),
    () => failures<Point>(points.sublist(0, 3), points.sublist(3)),
    () => during<int>([1, 2, 3], [7, 8], 99),
    () => during<double>([1.5, 2.5, 3.5], [7.5, 8.5], 99.5),
    () => during<String>(['a', 'b', 'c'], ['x', 'y'], 'extra'),
    () => during<Point>(points.sublist(0, 3), points.sublist(3, 5), points[8]),
    () => miscounted<int>([1, 2, 3], [7, 8]),
    () => miscounted<String>(['a', 'b', 'c'], ['x', 'y']),
    () => itself<int>([1, 2, 3]),
    () => itself<double>([1.5, 2.5, 3.5]),
    () => itself<String>(['a', 'b', 'c']),
    () => itself<Point>(points.sublist(0, 3)),
    () => sources<int>([1, 2, 3], [
          const [4, 5],
          List.filled(2, 6),
          [7, 8, 9, 10, 11, 12, 13],
          <int>[],
          Uint8List.fromList([1, 200]),
          Int64List.fromList([-1, 1 << 62]),
          Uint8List.sublistView(Uint8List.fromList([1, 2, 3, 4]), 1, 3),
          Uint8List.fromList([5, 6]).asUnmodifiableView(),
          Uint16List(1).buffer.asInt8List(),
          {3, 1, 2},
          ListQueue.of([4, 5]),
          Iterable.generate(3),
        ]),
    () => sources<double>([1.5, 2.5], [
          const [4.5, 5.5],
          Float64List.fromList([double.infinity, -0.0]),
          Float32List.fromList([0.5]),
        ]),
    () => sources<num>(<num>[1, 2.5], [
          <int>[4, 5],
          <double>[4.5],
          Uint8List.fromList([9]),
        ]),
    () => sources<int?>([1, null], [
          [null, 4],
          <int>[5],
        ]),
    () => lengths<int>([1, 2]),
    () => lengths<double>([1.5, 2.5]),
    () => lengths<String>(['a', 'b']),
    () => lengths<Point>(points.sublist(0, 2)),
  ];
  for (final test in tests) {
    test();
  }
}
