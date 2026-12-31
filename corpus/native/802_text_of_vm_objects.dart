// Compare print, explicit toString, interpolation and safe text through Object.
// Cover generic weak references and finalizers, labels and isolate objects.
// Check ordinary SDK classes and distinguish a captured stack from a string trace.
import 'dart:async';
import 'dart:developer';
import 'dart:isolate';
import 'dart:typed_data';

class P {}

void show(Object value) {
  print(value);
  print('${value.toString()} | $value | ${Error.safeToString(value)}');
}

void main() {
  show(WeakReference(P()));
  show(WeakReference<Object>(P()));
  show(Finalizer<int>((_) {}));
  show(Finalizer<List<String?>>((_) {}));
  show(Finalizer<int Function(String)?>((_) {}));
  show(WeakReference(<int Function(String)?>[]));
  print(<int Function(String)?>[].runtimeType);
  show(Capability());
  show(UserTag('a'));
  show(UserTag('café 😀'));
  show(UserTag.defaultTag);
  final raw = RawReceivePort();
  show(raw);
  show(raw.sendPort);
  raw.close();
  final port = ReceivePort();
  show(port);
  port.close();
  show(TransferableTypedData.fromList([Uint8List(3)]));
  show(Isolate.current);
  show(Isolate.current.controlPort);
  show(StackTrace.empty);
  show(StackTrace.fromString('trace'));
  final trace = StackTrace.current;
  print(Error.safeToString(trace) == trace.toString());
  show(Expando<int>('x'));
  show(Stopwatch());
  show(StreamController<int>()..close());
  show(Completer<int>());
  show(Zone.current);
  show(P());
}
