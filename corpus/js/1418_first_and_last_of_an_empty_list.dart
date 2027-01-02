// ddc-wrong: dartdevc 3.6.2 and 3.14.5 throw the error of an index, and not `StateError`, for an empty list (UP271); the VM and dart2js are right.
// The setters `first` and `last` of an empty list throw the error of the getters.
import 'dart:collection';
import 'dart:typed_data';

class Own extends ListBase<int> {
  final List<int> inner = [];
  int get length => inner.length;
  set length(int value) => inner.length = value;
  int operator [](int index) => inner[index];
  void operator []=(int index, int value) => inner[index] = value;
}

String run(void Function() body) {
  try {
    body();
    return 'done';
  } on StateError catch (e) {
    return 'StateError ${e.message}';
  } on RangeError {
    return 'RangeError';
  }
}

void main() {
  final lists = <String, List<int> Function()>{
    'growable': () => [],
    'fixed': () => List.filled(0, 0),
    'generated': () => List.generate(0, (i) => i, growable: false),
    'cast': () => <num>[].cast<int>(),
    'own': Own.new,
    'one': () => [7],
    'bytes': () => Uint8List(2),
  };
  lists.forEach((name, make) {
    final list = make();
    dynamic any = list;
    print('$name ${run(() => list.first = 1)}, ${run(() => list.last = 2)}');
    print('$name ${run(() => any.first = 3)}, ${run(() => any.last = 4)}');
    print('$name $list');
  });
}
