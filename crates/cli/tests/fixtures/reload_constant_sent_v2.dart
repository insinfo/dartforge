import 'dart:async';
import 'dart:isolate';

class P {
  final int n;
  const P() : n = 2;
  @override
  String toString() => 'P $n';
}

const p = P();
final saved = p;
late final SendPort to;

void worker(SendPort reply) {
  final inbox = ReceivePort();
  reply.send(inbox.sendPort);
  inbox.listen((m) => reply.send('$m'));
}

String last = '';

void main() {
  print('main');
  print(saved);
  final reply = ReceivePort();
  reply.listen((m) {
    if (m is SendPort) {
      to = m;
      Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
    } else {
      last = '$m';
    }
  });
  Isolate.spawn(worker, reply.sendPort);
}

void tick() {
  if (last == '') {
    to.send(saved);
  } else {
    print('v2 $saved $p $last');
  }
}
