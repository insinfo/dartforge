String added(List<int> list, Iterable<int> other) {
  try {
    list.addAll(other);
    return '$list';
  } on ConcurrentModificationError catch (e) {
    return 'throws ${identical(e.modifiedObject, list)} $list';
  } on UnsupportedError {
    return 'unsupported $list';
  }
}

void main() {
  final one = [1, 2, 3];
  print(added(one, one));
  final empty = <int>[];
  print(added(empty, empty));
  print(added([1], [2, 3]));
  print(added([1], const [2, 3]));
  print(added([1], const []));
  print(added([1], {2, 3}));
  print(added(const [1], [2]));
  print(added(List.filled(2, 0), [2]));
  final from = [1, 2];
  print(added(from, from.map((x) => x * 2)));
  print(added(from, from.reversed));
  print(added(from, from.toList()));
}
