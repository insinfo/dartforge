import 'dart:async';
import 'dart:isolate';

// The microtasks of an event that threw wait for the next one that somebody hears.
void main() {
  Isolate.current.setErrorsFatal(false);
  final port = RawReceivePort();
  port.handler = (Object? message) {
    if (message == 1) {
      scheduleMicrotask(() => print('microtask'));
      throw StateError('boom');
    }
    print('handler');
    port.close();
  };
  final closed = RawReceivePort();
  port.sendPort.send(1);
  Isolate.current.controlPort.send('x');
  closed.sendPort.send('y');
  closed.close();
  port.sendPort.send(2);
}
