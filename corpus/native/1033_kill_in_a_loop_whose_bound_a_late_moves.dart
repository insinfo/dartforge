// The initializer of a `late` local, run inside the loop, moves the bound far away:
// the loop no longer ends by itself, and `kill` must still stop the isolate (N279).
import 'dart:isolate';

void work(SendPort started) {
  var n = 3;
  late final int more = (n = 1 << 62);
  var sum = 0;
  for (var i = 0; i < n; i++) {
    if (i == 2) {
      sum = more;
      started.send('started');
    }
    sum ^= i;
  }
  started.send('finished $sum');
}

Future<void> main() async {
  final port = ReceivePort();
  final isolate = await Isolate.spawn(
    work,
    port.sendPort,
    onExit: port.sendPort,
  );
  await for (final message in port) {
    print(message);
    if (message == null) break;
    if (message == 'started') isolate.kill(priority: Isolate.immediate);
  }
  port.close();
}
