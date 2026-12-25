// Check the development protocol version and the isolate control port token
// through both spellings, plus the product profile's zero version and null ID.
// A VM without a running server reports a null URI in both profiles.
import 'dart:developer';
import 'dart:ffi';
import 'dart:isolate';

Future<void> main() async {
  const product = bool.fromEnvironment('dart.vm.product');
  final info = await Service.getInfo();
  print([info.majorVersion == (product ? 0 : 4),
    info.minorVersion == (product ? 0 : 16), info.serverUri == null]);
  final isolate = Isolate.current;
  final expected = product ? null : 'isolates/${isolate.controlPort.nativePort}';
  print(Service.getIsolateId(isolate) == expected);
  print(Service.getIsolateID(isolate) == expected);
}
