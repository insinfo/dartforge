import 'dart:isolate';

final first = named('first'), second = named('second'), third = named('third');

RawReceivePort named(String name) {
  final port = RawReceivePort();
  port.handler = (Object? message) {
    if (message == null) return port.close();
    print('$name: ${message is List ? message[0] : message}');
  };
  return port;
}

class Failure {
  Failure(this.name, this.change);
  final String name;
  final void Function(Isolate) change;

  @override
  String toString() {
    change(Isolate.current);
    return name;
  }
}

// The text of an error is made before its listeners are looked for.
void main() {
  Isolate.current
    ..setErrorsFatal(false)
    ..addErrorListener(first.sendPort);
  final errors = [
    Failure('another one', (i) {
      i
        ..removeErrorListener(first.sendPort)
        ..addErrorListener(second.sendPort);
    }),
    Failure('one more', (i) {
      i
        ..addErrorListener(first.sendPort)
        ..addErrorListener(third.sendPort);
    }),
    // The same ones in another order.
    Failure('the other order', (i) {
      i
        ..removeErrorListener(first.sendPort)
        ..removeErrorListener(second.sendPort)
        ..addErrorListener(first.sendPort)
        ..addErrorListener(second.sendPort);
    }),
    Failure('none', (i) {
      for (final p in [first, second, third]) {
        i.removeErrorListener(p.sendPort);
      }
    }),
  ];
  final port = RawReceivePort();
  port.handler = (int n) {
    if (n < errors.length) {
      port.sendPort.send(n + 1);
      throw errors[n];
    }
    for (final p in [first, second, third]) {
      p.sendPort.send(null);
    }
    port.close();
  };
  port.sendPort.send(0);
}
