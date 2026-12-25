import 'dart:typed_data';

void main() {
  final l = Uint8List(4);
  l[1] = 2;
  print('$l ${Float64List.fromList([1.5])} ${l.sublist(1)}');
}
