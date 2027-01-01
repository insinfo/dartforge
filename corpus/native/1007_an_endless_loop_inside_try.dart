// sdk-3.14: vm-wrong: UP141, the compiler of the VM aborts on the empty loop.
// An empty loop that never ends, inside `try`: another isolate stops it, and
// nothing of the `catch` or the `finally` runs.
import 'dart:isolate';

void withFinally(SendPort port) {
  try {
    port.send('finally: started');
    while (true) {}
  } finally {
    port.send('finally: ran');
  }
}

void withCatch(SendPort port) {
  try {
    port.send('catch: started');
    while (true) {}
  } catch (_) {
    port.send('catch: ran');
  }
}

Future<void> stop(void Function(SendPort) entry) async {
  final messages = ReceivePort();
  final isolate =
      await Isolate.spawn(entry, messages.sendPort, onExit: messages.sendPort);
  await for (final message in messages) {
    if (message == null) break;
    print(message);
    // Long enough for the loop to be optimized.
    await Future<void>.delayed(const Duration(seconds: 1));
    isolate.kill(priority: Isolate.immediate);
  }
  messages.close();
  print('ended');
}

Future<void> main() async {
  await stop(withFinally);
  await stop(withCatch);
}
