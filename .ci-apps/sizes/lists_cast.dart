import 'dart:typed_data';

void main() {
  final Object l = Uint8List(4);
  try {
    print(l as List<String>);
  } catch (e) {
    print(e);
  }
}
