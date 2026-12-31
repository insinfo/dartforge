// Uncaught errors in timers, microtasks and messages with
// `setErrorsFatal(false)` (N127): the other events go on, and the microtasks
// that were waiting run only after the next event that ends well, as in
// `_Timer._runTimers`. A listener receives the errors; a fatal one ends the
// isolate.
import 'dart:async';
import 'dart:io';
import 'dart:isolate';

final self = Isolate.current;
const delay = Duration(milliseconds: 1);

class BadDescription {
  @override
  String toString() => throw 'description failed';
}

void worker(SendPort port) {
  self.addErrorListener(port);
  self.setErrorsFatal(false);
  scheduleMicrotask(() => port.send('microtask'));
  Timer.run(() {
    port.send('first');
    throw 'recover';
  });
  Timer.run(() {
    port.send('second');
    self.setErrorsFatal(true);
    throw 'stop';
  });
  Timer.run(() => port.send('unreachable'));
  throw 'entry';
}

Future<void> isolate() async {
  final messages = ReceivePort();
  final log = [];
  await Isolate.spawn(worker, messages.sendPort, onExit: messages.sendPort);
  await for (final message in messages) {
    if (message == null) break;
    log.add(message is List ? message[0] : message);
  }
  print('isolate $log');
}

Future<void> expired() async {
  final log = [];
  final done = Completer<void>();
  void at(String name, {bool raise = false, bool inner = false}) =>
      Timer(delay, () {
        log.add(name);
        scheduleMicrotask(() {
          log.add('m$name');
          if (inner) throw name;
        });
        scheduleMicrotask(() => log.add('n$name'));
        if (raise) throw name;
      });
  at('a', raise: true);
  at('b');
  at('c', inner: true);
  at('d');
  Timer(delay, done.complete);
  sleep(const Duration(milliseconds: 20));
  await done.future;
  print('expired $log');
}

Future<void> periodic() async {
  final log = [];
  final timer = Timer.periodic(delay, (t) {
    log.add('tick');
    if (log.length == 2) throw 1.5;
  });
  await Future<void>.delayed(const Duration(milliseconds: 40));
  print('periodic $log ${timer.isActive} ${timer.tick >= 2}');
  timer.cancel();
  print('canceled ${timer.isActive}');
}

Future<void> messages() async {
  final log = [];
  final done = Completer<void>();
  final port = ReceivePort();
  port.listen((message) {
    log.add(message);
    scheduleMicrotask(() => log.add('m$message'));
    if (message == 1) throw 'message';
    if (message == 3) done.complete();
  });
  for (var i = 1; i <= 3; i++) {
    port.sendPort.send(i);
  }
  await done.future;
  port.close();
  print('messages $log');
}

Future<void> listener() async {
  final errors = ReceivePort();
  final reports = [];
  final done = Completer<void>();
  self.addErrorListener(errors.sendPort);
  errors.listen((report) {
    reports.add((report as List)[0]);
    if (reports.length == 3) done.complete();
  });
  Timer.run(() => throw 1.5);
  Timer.run(() => throw 'text');
  Timer.run(() => throw BadDescription());
  await done.future;
  self.removeErrorListener(errors.sendPort);
  errors.close();
  print('listener $reports');
}

Future<void> main() async {
  await isolate();
  self.setErrorsFatal(false);
  await expired();
  await periodic();
  await messages();
  await listener();
  Timer.run(() {
    scheduleMicrotask(() => print('lost: no event follows'));
    throw 'last';
  });
}
