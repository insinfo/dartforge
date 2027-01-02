import 'dart:async';
import 'dart:isolate';

String at(Object? Function() read) {
  try {
    return '${read()}';
  } on Error {
    return 'unset';
  }
}

class Item {
  late String b;
  late String c = 'c$a';
  int a;
  Item(this.a);
}

/// The message that waits in the queue of the other isolate, which is paused.
List<Object> message() => [
      Item(1)..b = 'two',
      Item(3),
      {'again': Item(5)..b = 'six'}
    ];

String shown(Object? o) {
  final [Item first, Item second, Map<String, Item> more] = o as List;
  return [
    for (final i in [first, second, more['again']!])
      '${i.a} ${at(() => i.b)} ${i.c}'
  ].join(' | ');
}

void echo(SendPort reply) {
  final port = ReceivePort();
  reply.send(port.sendPort);
  port.listen(reply.send);
}

final got = <Object?>[];
Isolate? other;

Future<void> start() async {
  final port = ReceivePort(), sendPort = Completer<SendPort>();
  port.listen((m) => m is SendPort ? sendPort.complete(m) : got.add(m));
  final started = await Isolate.spawn(echo, port.sendPort);
  final to = await sendPort.future;
  started.pause(started.pauseCapability!);
  // The requests are served in order: with this answer, it is paused.
  final ping = ReceivePort();
  started.ping(ping.sendPort);
  await ping.first;
  ping.close();
  to.send(message());
  other = started;
}

void main() {
  print('main');
  start();
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() {
  other!.resume(other!.pauseCapability!);
  if (got.isNotEmpty) print('v3 ${shown(got.single)}');
}
