import 'dart:async';
import 'dart:isolate';

class K {
  int a = 1;
  int b = 2;
}

final k = K();

@pragma('vm:never-inline')
int step() => 2;

/// Computes, without the event loop, until an edit makes `step` give 3.
void worker(SendPort main) {
  k.a;
  var seen = 0;
  while (seen != 3) {
    final now = step();
    if (now != seen) main.send('computing ${seen = now}');
  }
  final port = ReceivePort();
  port.listen((_) => main.send(state()));
  main.send(port.sendPort);
}

String state() => 'ended 2, fields ${k.a} ${k.b}';

SendPort? other;
String last = '';

void main() {
  print('main');
  final port = ReceivePort();
  port.listen((m) => m is SendPort ? other = m : last = m as String);
  Isolate.spawn(worker, port.sendPort);
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() {
  if (last.startsWith('computing 2')) print('v2 $last');
  other?.send(null);
}
