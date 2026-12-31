// vm-wrong: a paused isolate stops the events of its queue, not the control messages, so it answers a `ping` with `Isolate.beforeNextEvent` at once (documentation of `Isolate.pause` and `Isolate.ping`; tests/lib/isolate/ping_pause_test.dart, which the VM skips for dartbug.com/37787). The VM 3.6.2 and 3.14.5 only answer after the `resume`.
import 'dart:async';
import 'dart:isolate';

void child(SendPort main) {
  final port = RawReceivePort();
  port.handler = (message) {
    main.send(message);
    if (message == 'last') port.close();
  };
  main.send(port.sendPort);
}

Future<void> ping(Isolate isolate, int priority, String name, String state) async {
  final answer = ReceivePort();
  isolate.ping(answer.sendPort, response: name, priority: priority);
  final got = await answer.first.timeout(const Duration(seconds: 3), onTimeout: () => 'no answer');
  print('$state: $got');
}

Future<void> main() async {
  final messages = ReceivePort();
  final received = StreamIterator(messages);
  final isolate = await Isolate.spawn(child, messages.sendPort);
  await received.moveNext();
  final echo = received.current as SendPort;

  final capability = isolate.pause();
  echo.send('first');
  await ping(isolate, Isolate.immediate, 'immediate', 'paused');
  await ping(isolate, Isolate.beforeNextEvent, 'before the next event', 'paused');
  isolate.resume(capability);
  echo.send('last');
  // The message sent before the answers waited for the resume.
  while (await received.moveNext()) {
    print('event: ${received.current}');
    if (received.current == 'last') break;
  }
  messages.close();
}
