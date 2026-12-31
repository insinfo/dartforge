// diverge-ddc: DDC writes the JavaScript text of a native object ([object DataView])
// prod-follows-dart2js: the class name in the text is the one of its library, not the VM's
// The text of a buffer and of a `ByteData`, which have no `toString` of their
// own, alone, in a string and in a list, through a view and through a
// read-only view; the typed lists write their elements.
import 'dart:typed_data';

class Own {
  final ByteData data = ByteData(2);
  @override
  String toString() => 'Own($data)';
}

String text(Object? o) => o.toString();
String dynamicText(dynamic o) => o.toString();

void main() {
  final data = ByteData(4);
  final buffer = data.buffer;
  print(data);
  print(buffer);
  print('$data $buffer');
  print([data, buffer]);
  print({'a': data, 'b': buffer});
  print(text(data) + text(buffer));
  print(dynamicText(data) + dynamicText(buffer));
  print((StringBuffer()..write(data)..write(buffer)).toString());
  print(Uint8List(8).buffer);
  print(ByteData.view(Uint8List(8).buffer, 2));
  print(ByteData.sublistView(Uint16List(4), 1));
  print(Own());
  final String Function() tear = data.toString;
  print(tear());
  print(Error.safeToString(data));
  print(Error.safeToString(buffer));
  final list = Uint8List.fromList([1, 2, 3]);
  print('$list ${list.asUnmodifiableView()} ${Float64List(1)}');
  print(data == data && buffer == data.buffer);
}
