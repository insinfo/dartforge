// `Isolate.kill` on the main isolate before the next event (N128): the event
// and its microtasks end first.
import 'dart:async';
import 'dart:isolate';

void main() {
  final log = [];
  Timer.run(() => print('next'));
  scheduleMicrotask(() => print('main deferred $log'));
  try {
    Isolate.current.kill();
    log.add('after');
  } finally {
    log.add('finally');
  }
}
