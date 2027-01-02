import 'dart:isolate';

final port = RawReceivePort();

class Failure {
  @override
  String toString() {
    print('error text');
    Isolate.current.removeErrorListener(port.sendPort);
    throw 'description failed';
  }
}

class Trace implements StackTrace {
  @override
  String toString() {
    print('trace text');
    Isolate.current.addErrorListener(port.sendPort);
    return 'trace';
  }
}

void main() {
  port.handler = (m) {
    print('heard $m');
    port.close();
  };
  Isolate.current
    ..setErrorsFatal(false)
    ..addErrorListener(port.sendPort);
  Error.throwWithStackTrace(Failure(), Trace());
}
