// `setErrorsFatal(true)` again (N127): the next uncaught error ends the
// program with code 255, and the timers that remain do not run.
import 'dart:async';
import 'dart:isolate';

void main() {
  final self = Isolate.current;
  self.setErrorsFatal(false);
  scheduleMicrotask(() => print('microtask of main'));
  Timer.run(() {
    print('one');
    throw 'ignored';
  });
  Timer.run(() {
    print('two');
    self.setErrorsFatal(true);
  });
  Timer.run(() {
    print('three');
    throw 'fatal';
  });
  Timer.run(() => print('unreachable'));
  throw 'ignored too';
}
