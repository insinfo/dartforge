// `NativeFinalizer.callback` (Dart 3.14) gives back the callback of the
// constructor; `DynamicLibrary.codeAsset` of an id that nothing registered.
import 'dart:ffi';

void main() {
  final address = Pointer<NativeFinalizerFunction>.fromAddress(4096);
  final callback = NativeFinalizer(address).callback;
  print([
    callback.address,
    callback == address,
    callback.hashCode == 4096.hashCode,
  ]);
  final NativeFinalizer finalizer = NativeFinalizer(nullptr.cast());
  final dynamic unknown = finalizer;
  print([finalizer.callback == nullptr, unknown.callback == nullptr]);
  for (final id in ['package:a/b.dart', '']) {
    try {
      print(DynamicLibrary.codeAsset(id));
    } on ArgumentError catch (e) {
      print(e);
    }
  }
}
