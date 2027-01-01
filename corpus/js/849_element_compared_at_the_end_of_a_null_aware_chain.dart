// The comparison of an element and the reads of a list at the end of a `?.` chain.
import 'dart:typed_data';

class Lists<E> {
  final List<E> list;
  final Uint8List bytes = Uint8List.fromList([7, 8]);
  final Float64List reals = Float64List.fromList([1, 2.5]);
  Lists<E>? next;
  Lists(this.list);
  bool first(Lists<E>? other, E x) => other?.list[0] == x;
  bool firstIsNot(Lists<E>? other, E x) => other?.list[0] != x;
}

int at(int i) {
  print('index $i');
  return i;
}

void compare(Lists<Object?>? a, Lists<num>? n, Lists<int>? i, Lists<double>? d) {
  print([a?.list[0] == 1, a?.list[0] != 1, a?.list[0] == null, a?.list[0] != null]);
  print([n?.list[0] == 1, n?.list[0] != 1, n?.list[0] == 1.0, n?.list[0] == null]);
  print([i?.list[0] == 1, i?.list[0] != 1, i?.list[0] == null]);
  print([d?.list[0] == 1, d?.list[0] != 1, d?.list[0] == null]);
  print([a?.next?.list[at(0)] == 1, a?.next!.list[at(0)] != null, (a?.next?.list[0]) == null]);
  print([1 == a?.list[0], null == n?.list[at(0)], a?.list[0] == n?.list[0]]);
  print([a?.list.length, n?.list.length == 1, a?.bytes.length, a?.bytes[1] == 8, a?.reals[at(1)] == 2.5]);
  print([a?.bytes[0] == null, a?.reals[0] != null, a?.list.first == 1, a?.list.contains(1)]);
  var x = n?.list[0];
  print([x == 1, x == null, a?.list[0] == x]);
}

void main() {
  compare(null, null, null, null);
  print('--');
  compare(Lists<Object?>([1])..next = Lists<Object?>([null]), Lists<num>([1]), Lists<int>([1]), Lists<double>([1]));
  print('--');
  compare(Lists<Object?>(['x'])..next = Lists<Object?>([1]), Lists<num>([2.5]), Lists<int>([3]), Lists<double>([3]));
  final l = Lists<int?>([null, 1]);
  print([l.first(null, null), l.first(null, 1), l.first(l, null), l.firstIsNot(null, null), l.firstIsNot(null, 1), l.firstIsNot(l, 1)]);
  final s = Lists<num>([0.5]);
  print([s.first(null, 0.5), s.first(s, 0.5), s.firstIsNot(null, 0.5), s.firstIsNot(s, 0.5)]);
}
