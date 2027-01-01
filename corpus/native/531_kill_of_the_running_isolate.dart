// `Isolate.kill` of the isolate that calls it (N128): with `Isolate.immediate`
// nothing after the call runs, not even `catch` and `finally`; without it the
// event ends first. Also through another `Isolate` with the same control port,
// with a wrong capability, and from another isolate in an endless loop.
import 'dart:async';
import 'dart:isolate';

void immediate(SendPort port) {
  final self = Isolate.current;
  self.addOnExitListener(port, response: 'exit');
  self.setErrorsFatal(false);
  scheduleMicrotask(() => port.send('microtask'));
  try {
    port.send('before');
    self.kill(priority: Isolate.immediate);
    port.send('after');
  } catch (_) {
    port.send('caught');
  } finally {
    port.send('finally');
  }
}

void handle(SendPort port) {
  final self = Isolate.current;
  Isolate(self.controlPort).kill(priority: Isolate.immediate);
  port.send('absent');
  Isolate(self.controlPort, terminateCapability: Capability())
      .kill(priority: Isolate.immediate);
  port.send('wrong');
  final other = Isolate(self.controlPort,
      terminateCapability: self.terminateCapability);
  other.kill(priority: Isolate.immediate);
  port.send('after');
}

void deferred(SendPort port) {
  Timer.run(() => port.send('next'));
  try {
    Isolate.current.kill();
    port.send('after');
    scheduleMicrotask(() => port.send('microtask'));
  } finally {
    port.send('finally');
  }
}

void busy(SendPort port) {
  try {
    port.send('busy');
    // The VM of 3.14.5 may abort on an empty loop here (UP141).
    for (var i = 0;; i++) {}
  } finally {
    port.send('finally');
  }
}

Future<void> run(String name, void Function(SendPort) entry,
    {bool remote = false, bool listen = false}) async {
  final messages = ReceivePort();
  final isolate = await Isolate.spawn(entry, messages.sendPort,
      onExit: listen ? null : messages.sendPort, onError: messages.sendPort);
  final log = [];
  await for (final message in messages) {
    if (message == null || message == 'exit') {
      log.add('exit');
      break;
    }
    log.add(message);
    if (remote && message == 'busy') {
      isolate.kill(priority: Isolate.immediate);
    }
  }
  messages.close();
  print('$name $log');
}

Future<void> main() async {
  await run('immediate', immediate, listen: true);
  await run('handle', handle);
  await run('deferred', deferred);
  await run('remote', busy, remote: true);
}
