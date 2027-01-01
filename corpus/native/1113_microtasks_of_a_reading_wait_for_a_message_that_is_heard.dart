import 'dart:async';
import 'dart:isolate';

bool armed = false;

class Key {
  Key(this.name, {this.fails = false});

  final String name;
  final bool fails;

  @override
  int get hashCode {
    if (armed) {
      scheduleMicrotask(() => print('microtask of $name'));
      if (fails) throw StateError(name);
    }
    return 42;
  }
}

// What the reading of a message that nobody hears schedules waits for a message
// that somebody does.
void main() {
  Isolate.current.setErrorsFatal(false);
  final live = RawReceivePort();
  live.handler = (Object? message) {
    print('handler $message');
    if (message == 4) live.close();
  };
  final first = {Key('first'): 1}, second = {Key('second', fails: true): 2};
  armed = true;
  final closed = RawReceivePort();
  closed.sendPort.send(first);
  live.sendPort.send(1);
  live.sendPort.send(2);
  closed.sendPort.send(second);
  live.sendPort.send(3);
  live.sendPort.send(4);
  closed.close();
}
