import 'dart:async';
import 'dart:isolate';

bool armed = false;

class Key {
  @override
  int get hashCode {
    if (armed) scheduleMicrotask(() => print('microtask of a key'));
    return 42;
  }
}

// A message to a port without a handler does not run the microtasks that wait.
void main() {
  Isolate.current.setErrorsFatal(false);
  final deaf = RawReceivePort(), live = RawReceivePort();
  live.handler = (Object? message) {
    print('handler $message');
    if (message == 1) {
      scheduleMicrotask(() => print('microtask of an error'));
      throw StateError('boom');
    }
    if (message == 4) {
      live.close();
      deaf.close();
    }
  };
  final map = {Key(): 1};
  armed = true;
  live.sendPort.send(1);
  deaf.sendPort.send('unheard');
  live.sendPort.send(2);
  deaf.sendPort.send(map);
  live.sendPort.send(3);
  Timer.run(() {
    print('timer');
    live.sendPort.send(4);
  });
}
