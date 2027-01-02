// vm-wrong: a paused isolate stops the events of its queue, not the control messages, so a `kill` with `Isolate.beforeNextEvent` ends it at once (documentation of `Isolate.pause` and `Isolate.kill`: after the current event and the control events already scheduled). The VM 3.6.2 and 3.14.5 only end it after the `resume`, by the same defect as its `ping` (UP92).
import 'dart:async';
import 'dart:isolate';

void child(SendPort main) {
  final port = RawReceivePort();
  port.handler = (message) => print('event: $message');
  main.send(port.sendPort);
}

Future<void> main() async {
  final ready = ReceivePort(), exit = ReceivePort();
  final isolate = await Isolate.spawn(child, ready.sendPort, onExit: exit.sendPort);
  final echo = await ready.first as SendPort;
  var ended = false;
  final end = exit.first.then((_) => ended = true);

  final capability = isolate.pause();
  echo.send('an event waits for the resume');
  isolate.kill();
  await end.timeout(const Duration(seconds: 3), onTimeout: () => false);
  print('ended while paused: $ended');
  isolate.resume(capability);
  await end;
  print('ended');
}
