import 'dart:isolate';

class Key {
  bool armed = false;

  @override
  int get hashCode {
    if (armed) throw StateError('reading');
    return 42;
  }
}

// The isolate reads a message, which hashes again the keys of a map, and only then looks
// for the handler: an error there stops the handler, and a port that closed meanwhile does
// not avoid it.
void main() {
  final errors = RawReceivePort();
  errors.handler = (Object? error) {
    if (error is List) {
      print('listener: ${error[0]}');
    } else {
      errors.close();
    }
  };
  Isolate.current.addErrorListener(errors.sendPort);
  Isolate.current.setErrorsFatal(false);

  final port = RawReceivePort();
  port.handler = (Object? message) {
    print('handler: $message');
    if (message == null) {
      port.close();
      errors.sendPort.send(null);
    }
  };
  final closed = RawReceivePort();
  final key = Key();
  final map = {key: 1};
  key.armed = true;
  port.sendPort.send([map]);
  port.sendPort.send('second');
  closed.sendPort.send(map);
  closed.close();
  Isolate.current.controlPort.send([1]);
  port.sendPort.send(null);
}
