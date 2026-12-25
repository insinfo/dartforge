// Compare the prefix and agreement of all text paths without pinning addresses.
// A zero-length external typed list exposes its external class without reading memory.
import 'dart:ffi';

void check(Object value, String prefix) {
  final text = value.toString();
  print('${text.startsWith(prefix)} ${text == '$value'} ${text == Error.safeToString(value)}');
}

void main() {
  check(nullptr, 'Pointer: address=0x');
  check(Pointer<Int32>.fromAddress(123), 'Pointer: address=0x');
  check(NativeFinalizer(nullptr), '_NativeFinalizer Pointer: address=0x');
  check(DynamicLibrary.process(), 'DynamicLibrary: handle=0x');
  check(DynamicLibrary.executable(), 'DynamicLibrary: handle=0x');
  print(Error.safeToString(nullptr.cast<Uint8>().asTypedList(0)));
}
