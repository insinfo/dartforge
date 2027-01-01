// A list takes the elements of another one in one step: the storages change shape on the
// way (numbers alone, then mixed), the ranges overlap, and the elements live on by the
// list that took them. And `<E>[]` has the type that it is asked for, also where one place
// of the program makes lists of several types.
class Node {
  final int id;
  Node? next;
  Node(this.id);
  @override
  String toString() => 'N$id';
}

const big = 0x7fffffffffffffff;

String show(List<Object?> l) =>
    l.length <= 14 ? '$l' : '${l.sublist(0, 4)}..${l.sublist(l.length - 3)} ${l.length}';

String attempt(void Function() f) {
  try {
    f();
    return 'done';
  } on TypeError {
    return 'TypeError';
  } on RangeError {
    return 'RangeError';
  } on UnsupportedError {
    return 'UnsupportedError';
  } on ConcurrentModificationError {
    return 'ConcurrentModificationError';
  }
}

List<T> none<T>() => <T>[];

void joined<T>(String name, List<T> to, List<T> of) {
  final all = List<T>.of(to)..addAll(of);
  final front = List<T>.of(to)..insertAll(0, of);
  final middle = List<T>.of(to)..insertAll(to.length ~/ 2, of);
  final fresh = none<T>()..addAll(of);
  final spread = <T>[...to, ...of, ...to];
  final plus = List<T>.of(to) + of;
  print('$name ${show(all)} ${show(front)} ${show(middle)}');
  print('  ${show(fresh)} ${show(spread)} ${show(plus)}');
  // Every list still takes an element of its own.
  for (final l in [all, front, middle, fresh, spread, plus]) {
    l.add(of.first);
    l.insert(1, to.isEmpty ? of.last : to.last);
    if (l.length < 3) print('short');
  }
  print('  ${show(all)} ${show(fresh)} ${to.length} ${of.length}');
}

void types() {
  // One place, several types, twice.
  for (var i = 0; i < 2; i++) {
    final lists = [
      none<int>(), none<double>(), none<bool>(), none<String>(), none<num>(),
      none<int?>(), none<Object?>(), none<dynamic>(), none<List<int>>(),
    ];
    print(lists.map((l) => l.runtimeType).join(' '));
    print(lists.map((l) => attempt(() => l.add(1))).join(' '));
    print(lists.map((l) => attempt(() => l.addAll(<int>[1, big]))).join(' '));
    print(lists.join(' '));
  }
  final a = none<int>(), b = none<int>();
  a.add(1);
  print('$a $b ${identical(a, b)}');
}

void constants() {
  final List<Object?> a = const <int>[], b = const <int>[], c = const [], d = const <String>[];
  print('${identical(a, b)} ${identical(a, c)} ${identical(a, d)} ${c.runtimeType} ${a is List<int>}');
  for (final l in [a, c, d]) {
    print('${l.length} ${attempt(() => l.add(1))} ${attempt(() => l.addAll(const []))} '
        '${[...l, 1, ...l]} ${attempt(() => l.toList().add(null))}');
  }
}

// More elements than a page of the heap holds, which all get a box on the way.
void long() {
  const n = 9000;
  final ints = List<int>.generate(n, (i) => i.isEven ? big - i : i);
  final doubles = List<double>.generate(n, (i) => i + 0.5);
  final nums = <num>[1, 2]..insertAll(1, ints);
  nums.addAll(doubles);
  final objects = <Object>['a', 'b']..insertAll(1, doubles);
  objects.addAll(ints);
  var wrong = 0;
  for (var i = 0; i < n; i++) {
    if (nums[i + 1] != ints[i] || objects[i + 1] != doubles[i]) wrong++;
    if (nums[i + n + 2] != doubles[i] || objects[i + n + 2] != ints[i]) wrong++;
  }
  print('${nums.length} ${objects.length} $wrong ${nums.first} ${nums[n + 1]} ${objects[n + 1]}');
}

void overlaps() {
  final ints = [for (var i = 0; i < 9; i++) i == 4 ? big : i];
  final doubles = [for (var i = 0; i < 9; i++) i / 2];
  final nodes = [for (var i = 0; i < 9; i++) Node(i)];
  final mixed = <Object?>[1, 2.5, null, 'x', true, big, -0.0, nodes[0]];
  for (final l in <List<Object?>>[ints, doubles, nodes, mixed]) {
    final right = l.toList()..setRange(2, 7, l, 0);
    right.setRange(1, 6, right);
    final left = l.toList();
    left.setRange(0, 5, left, 3);
    final self = l.toList()..insertAll(3, l);
    final cut = l.toList()..removeRange(1, 6);
    cut.removeAt(0);
    final short = l.toList()..length = 2;
    final tiny = l.toList()..length = 7;
    print('${show(right)} ${show(left)} ${show(self)}');
    print('  $cut $short $tiny ${attempt(() => l.addAll(l))} ${l.length}');
  }
}

void wider() {
  final List<num> nums = <num>[1, 2.5];
  nums.addAll(<int>[3, big]);
  nums.insertAll(1, <double>[0.5, double.infinity]);
  nums.setRange(0, 2, <int>[7, 8]);
  print(nums);
  final List<num> ints = <int>[1, 2];
  print('${attempt(() => ints.addAll(<num>[3, 4]))} ${attempt(() => ints.addAll(<int>[3, 4]))} '
      '${attempt(() => ints.insertAll(0, <double>[1.5]))} $ints');
  final List<Object?> objects = <Object?>[];
  objects.addAll(<bool>[true, false]);
  objects.addAll(<double>[1.5]);
  objects.addAll(const <int>[1, big]);
  objects.insertAll(2, List<int?>.filled(2, null));
  objects.insertAll(0, const ['a', null]);
  print(objects);
  print('${attempt(() => ints.insertAll(9, <int>[1]))} ${attempt(() => ints.insertAll(-1, const <int>[]))} '
      '${attempt(() => const <int>[1].toList(growable: false).addAll(<int>[1]))}');
}

// Lists that are old when they take young elements, small and large.
void alive() {
  final old = <List<Object?>>[
    <Node>[Node(-1)],
    <Object?>[for (var i = 0; i < 5000; i++) i],
    <num>[1],
  ];
  final junk = <Object>[];
  void work() {
    for (var i = 0; i < 40000; i++) {
      junk.add([i, '$i']);
      if (junk.length > 500) junk.length = 3;
    }
  }

  work();
  for (var round = 0; round < 3; round++) {
    old[0].addAll(<Node>[Node(round), Node(round + 10)..next = Node(round + 20)]);
    old[1].insertAll(2500, [Node(round), 'young $round', round + 0.5, big - round]);
    old[1].setRange(100 * round, 100 * round + 2, ['at $round', Node(round)]);
    old[2].insertAll(1, <double>[round + 0.25, round + 0.75]);
    work();
  }
  print(old[0]);
  print([for (final n in old[0].cast<Node>()) n.next?.id]);
  print(old[1].where((e) => e is! int || e > 5000).toList());
  print('${old[1].length} ${old[2]}');
}

void main() {
  joined<int>('int', [1, 2, 3], [big, 5]);
  joined<int>('empty int', [], [4]);
  joined<double>('double', [0.5, -0.0], [double.nan, 1, 2]);
  joined<bool>('bool', [true], [false, true]);
  joined<String>('String', ['a', 'b'], const ['c', 'd', 'e']);
  joined<num>('num', <int>[1, 2], <double>[1.5]);
  joined<num>('num', <double>[1.5], <int>[1, big]);
  joined<Object?>('Object?', <int>[1], <Object?>[null, 'x']);
  joined<int?>('int?', <int?>[null], <int>[1, 2]);
  joined<int>('many', List.generate(300, (i) => i), List.generate(200, (i) => -i));
  joined<Node>('Node', [Node(1)], [Node(2), Node(3)]);
  types();
  constants();
  long();
  overlaps();
  wider();
  alive();
}
