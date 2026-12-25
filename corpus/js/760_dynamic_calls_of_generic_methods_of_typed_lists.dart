// A generic method of a typed list, called through `dynamic` without type
// arguments, takes the bounds of its type parameters.
import 'dart:typed_data';

void show(String name, dynamic list) {
  print('$name map ${list.map((e) => e).toList()}');
  print('$name fold ${list.fold(0, (a, b) => a + b)}');
  print('$name expand ${list.expand((e) => [e, e]).toList().length}');
  print('$name whereType ${list.whereType().length}');
  print('$name cast ${list.cast().length}');
  print('$name typed ${list.map<String>((e) => '<${e.toInt()}>').toList()}');
  print('$name followedBy ${list.followedBy(list).length}');
}

void main() {
  show('Uint8List', Uint8List.fromList([1, 2, 3]));
  show('Uint8ClampedList', Uint8ClampedList.fromList([1, 300]));
  show('Int8List', Int8List.fromList([-1]));
  show('Uint16List', Uint16List.fromList([1, 2]));
  show('Int16List', Int16List.fromList([-2]));
  show('Uint32List', Uint32List.fromList([4]));
  show('Int32List', Int32List.fromList([-4, 4]));
  show('Float32List', Float32List.fromList([1.5]));
  show('Float64List', Float64List.fromList([2.5, 0.25]));
  show('view', Uint8List.sublistView(Uint8List.fromList([7, 8, 9]), 1));
  show('unmodifiable', Uint8List.fromList([5]).asUnmodifiableView());
  dynamic lanes = Int32x4List.fromList([Int32x4(1, 2, 3, 4)]);
  print(lanes.map((e) => e.y).toList());
  print(lanes.fold(0, (a, b) => a + b.w));
  final Iterable<int> bytes = Uint8List.fromList([1, 2]);
  dynamic map = bytes.map;
  print(map((e) => e + 1).toList());
  dynamic fold = (bytes as dynamic).fold;
  print(fold(0, (a, b) => a + b));
  dynamic list = <int>[1, 2];
  print(list.map((e) => e).toList());
}
