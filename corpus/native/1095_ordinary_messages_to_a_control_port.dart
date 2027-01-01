import 'dart:async';
import 'dart:isolate';

void work(SendPort main) {
  final commands = RawReceivePort();
  commands.handler = (_) {
    main.send('finished');
    commands.close();
  };
  main.send(commands.sendPort);
}

// An ordinary message to the control port asks for nothing: only the methods of
// `Isolate` do.
Future<void> main() async {
  final messages = ReceivePort();
  final isolate =
      await Isolate.spawn(work, messages.sendPort, onExit: messages.sendPort);
  await for (final m in messages) {
    if (m is SendPort) {
      isolate.controlPort.send([0, 3, messages.sendPort, 0, 'an answer']);
      isolate.controlPort.send([0, 4, isolate.terminateCapability, 0]);
      isolate.controlPort.send('text');
      m.send(null);
    } else if (m == null) {
      print('the isolate ended');
      messages.close();
    } else {
      print(m);
    }
  }
}
