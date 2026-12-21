// field_writes: a field used as the loop variable of a for-in
// (`for (xs in lists)`, also `await for`) is assigned without an Assign
// expression, so the scan does not see it: the field may then hold a const
// list or a List<int> in a List<num> field.

import 'dart:async';

class C {
  List<int> xs = [];
  List<num> nums = [];
  List<int>? maybe;

  void cycle(List<List<int>> all) {
    for (xs in all) {}
  }

  void cycleNums(List<List<int>> all) {
    for (nums in all) {}
  }

  void cycleMaybe(List<List<int>?> all) {
    for (maybe in all) {}
  }

  Future<void> cycleAsync(Stream<List<int>> s) async {
    await for (xs in s) {}
  }

  void add(int v) => xs.add(v);
  void addNum(num v) => nums.add(v);
  int maybeAdd(int v) {
    final m = maybe;
    if (m == null) return -1;
    m.add(v);
    return m.length;
  }
}

String attempt(Object? Function() f) {
  try {
    return 'ok ${f()}';
  } on UnsupportedError {
    return 'UnsupportedError';
  } on TypeError {
    return 'TypeError';
  } on Error {
    return 'Error';
  }
}

void main() {
  final c = C();
  c.cycle([const [1], [2]]);
  print(['growableLast', attempt(() => c.add(3)), c.xs]);
  c.cycle([
    [1],
    const [2]
  ]);
  print(['constLast', attempt(() => c.add(3)), c.xs]);
  c.cycleNums([
    <int>[1]
  ]);
  print(['covariant', attempt(() => c.addNum(1.5)), attempt(() => c.addNum(2))]);
  c.cycleMaybe([const [4]]);
  print(['maybe', attempt(() => c.maybeAdd(5))]);
  c.cycleMaybe([null]);
  print(['maybeNull', attempt(() => c.maybeAdd(5))]);

  final c2 = C();
  c2
      .cycleAsync(Stream.fromIterable([
        [1],
        const [9]
      ]))
      .then((_) {
    print(['async', attempt(() => c2.add(3)), c2.xs]);
  });
}
