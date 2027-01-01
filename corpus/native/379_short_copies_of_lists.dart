// The copies of a core list: the elements, the type argument, the length and the errors
// are those of the VM for every kind of list, and the copy shares nothing with the source.
class Box {
  final int v;
  const Box(this.v);
  @override
  String toString() => 'Box($v)';
}

String describe(List<Object?> l) {
  final head = l.length <= 4
      ? '$l'
      : '[${l.first}, ${l[1]}, ..., ${l.last}] ${l.length}';
  String can(void Function() f) {
    try {
      f();
      return 'yes';
    } on UnsupportedError {
      return 'no';
    } on TypeError {
      return 'TypeError';
    }
  }

  final all = can(() => l.add(l.isEmpty ? null : l.first));
  return '$head ${l is List<int>} ${l is List<num>} ${l is List<Box>} ${l is List<Box?>} add:$all';
}

void copies<T>(String name, List<T> source) {
  final before = '$source';
  final made = <String, List<T>>{
    'of': List<T>.of(source),
    'of fixed': List<T>.of(source, growable: false),
    'from': List<T>.from(source),
    'toList': source.toList(),
    'toList fixed': source.toList(growable: false),
    'unmodifiable': List<T>.unmodifiable(source),
    'sublist': source.sublist(0),
    'sublist end': source.sublist(source.length),
    'sublist part':
        source.sublist(source.length ~/ 3, source.length - source.length ~/ 3),
    'spread': [...source],
    'plus': source + source,
    'addAll': <T>[]..addAll(source),
  };
  print('$name: ${made.values.first.runtimeType}');
  made.forEach((k, v) => print('  $k: ${v.runtimeType} ${describe(v)}'));
  if (source.isNotEmpty) {
    final copy = List<T>.of(source)..[0] = source.last;
    copy.length = 1;
    print('  written: $copy ${'$source' == before}');
  }
}

/// `T` is not the type argument of the list it receives.
void wider(List<int> ints) {
  copies<num>('num of int', ints);
  copies<Object?>('Object? of int', ints);
  final all = List<num>.of(ints)..add(1.5);
  print('${all.last} ${all.runtimeType}');
  final objects = List<Object?>.of(ints)..[ints.length - 1] = 'x';
  print('${objects.last} ${ints.last}');
  // The copy keeps the class of `this`: a list of `int` stays one.
  final List<num> same = ints;
  final kept = same.toList();
  try {
    kept.add(1.5);
    print('added');
  } on TypeError {
    print('${kept.runtimeType} refuses a double');
  }
}

void main() {
  for (final n in [0, 1, 3, 8, 15, 16, 17, 64, 1000]) {
    copies('int $n', List<int>.generate(n, (i) => (1 << 62) + i));
    copies(
        'double $n', List<double>.generate(n, (i) => i / 2, growable: false));
    copies(
        'bool $n', List<bool>.unmodifiable(List.generate(n, (i) => i.isEven)));
    copies('Box $n', List<Box>.generate(n, Box.new));
    copies(
        'Box? $n', List<Box?>.generate(n, (i) => i % 3 == 0 ? null : Box(i)));
  }
  wider([1, 2, 3, 4, 5]);
  wider(const [7, 8]);
  copies('const', const [Box(1), Box(2)]);

  for (final f in <void Function()>[
    () => [1, 2, 3].sublist(4),
    () => [1, 2, 3].sublist(2, 1),
    () => [1, 2, 3].sublist(-1),
    () => List.of([1, 2], growable: false).sublist(0, 3),
  ]) {
    try {
      f();
      print('no error');
    } on RangeError catch (e) {
      print(e);
    }
  }

  // The copies of an old list of young objects, with collections in the middle.
  final old = List<Box>.generate(3000, Box.new);
  var kept = <List<Box>>[];
  for (var round = 0; round < 400; round++) {
    old[round * 7] = Box(-round);
    kept.add(
        round.isEven ? old.sublist(round * 7, round * 7 + 9) : List.of(old));
    if (kept.length > 20) kept = kept.sublist(10);
  }
  var sum = 0;
  for (final l in kept) {
    for (final b in l) {
      sum += b.v;
    }
  }
  print('${kept.length} $sum');
}
