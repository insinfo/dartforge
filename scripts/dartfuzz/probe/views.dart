import 'dart:typed_data';
void main() {
  Object b = ByteData(4);
  print(b);
  print('$b ${b.toString()} ${b.runtimeType}');
  print(ByteData.view(Uint8List(8).buffer, 2));
  print([ByteData(2)]);
  print(ByteData(2).asUnmodifiableView());
  print(Uint8List(2).buffer);
  print(Uint8List(2).buffer.runtimeType);
}
