// `rangeEquals` of the typed lists (Dart 3.14): short ranges, compared element
// by element, and long ones, compared as memory; lists, views and `ByteData`.
import 'dart:typed_data';

void check(String name, bool Function() body) {
  try {
    print('$name ${body()}');
  } on RangeError catch (e) {
    print('$name ${e.runtimeType} ${e.name}');
  }
}

void main() {
  for (final length in [0, 1, 8, 32, 33, 100]) {
    final a = Uint8List.fromList([for (var i = 0; i < length; i++) i * 7]);
    final b = Uint8List.fromList(a);
    print([length, a.rangeEquals(0, length, b)]);
    if (length == 0) continue;
    b[length - 1]++;
    print([a.rangeEquals(0, length, b), a.rangeEquals(0, length - 1, b)]);
  }

  // The same bytes at different places, through views.
  final bytes = Uint8List.fromList([for (var i = 0; i < 400; i++) i % 50]);
  final view = Uint8List.sublistView(bytes, 50, 300);
  print(view.rangeEquals(0, 200, bytes));
  print(view.rangeEquals(0, 200, bytes, 100));
  print(view.rangeEquals(0, 200, bytes, 101));
  print(bytes.rangeEquals(10, 90, bytes, 10));

  // The element size counts: the start is an index, not a byte.
  final shorts = Int16List.fromList([for (var i = 0; i < 120; i++) -i]);
  final part = Int16List.sublistView(shorts, 20);
  print(part.rangeEquals(0, 100, shorts, 20));
  print(part.rangeEquals(0, 100, shorts, 19));
  final words = Uint32List.fromList([for (var i = 0; i < 80; i++) i << 24]);
  print(words.rangeEquals(40, 80, words.sublist(40)));

  final signed = Int8List.fromList([for (var i = 0; i < 64; i++) i - 32]);
  print(signed.rangeEquals(0, 64, Int8List.fromList(signed)));
  final clamped = Uint8ClampedList.fromList([for (var i = 0; i < 64; i++) 999]);
  print(clamped.rangeEquals(0, 40, clamped, 24));

  final data = ByteData.sublistView(bytes);
  print(data.rangeEquals(0, 100, data, 50));
  print(data.rangeEquals(0, 100, data, 51));

  check('end', () => view.rangeEquals(0, 251, bytes));
  check('start', () => view.rangeEquals(-1, 10, bytes));
  check('reversed', () => view.rangeEquals(5, 4, bytes));
  check('other', () => view.rangeEquals(0, 100, bytes, 301));
  check('negative other', () => view.rangeEquals(0, 100, bytes, -1));
}
