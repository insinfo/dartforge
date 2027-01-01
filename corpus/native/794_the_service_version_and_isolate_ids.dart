// Check the development protocol version and the isolate control port token
// through both spellings, plus the product profile's zero version and null ID.
// A VM without a running server reports a null URI in both profiles.
import 'dart:developer';
import 'dart:ffi';
import 'dart:io' show Platform;
import 'dart:isolate';

Future<void> main() async {
  const product = bool.fromEnvironment('dart.vm.product');
  // The protocol of the VM of Dart 3.6 and of that of 3.14.
  final minor = Platform.version.startsWith('3.6') ? 16 : 21;
  final info = await Service.getInfo();
  print([info.majorVersion == (product ? 0 : 4),
    info.minorVersion == (product ? 0 : minor), info.serverUri == null]);
  final isolate = Isolate.current;
  final expected = product ? null : 'isolates/${isolate.controlPort.nativePort}';
  print(Service.getIsolateId(isolate) == expected);
  print(Service.getIsolateID(isolate) == expected);
}
