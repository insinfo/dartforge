import 'dart:io';
import 'dart:isolate';

Future<void> serve(SendPort ready) async {
  final s = await ServerSocket.bind(InternetAddress.loopbackIPv4, 0);
  ready.send(s.port);
  s.listen((c) => c.listen((_) {}, onDone: c.destroy, onError: (_) {}));
}

Object? kept;

Future<void> main() async {
  final port = ReceivePort();
  final server = await Isolate.spawn(serve, port.sendPort);
  final p = await port.first as int;
  for (final close in <Object? Function(dynamic)>[
    (s) => s.closeSync(),
    (s) => s.shutdown(SocketDirection.receive),
    (s) => s.shutdown(SocketDirection.send),
    (s) => s.shutdown(SocketDirection.both),
  ]) {
    final s = RawSynchronousSocket.connectSync(InternetAddress.loopbackIPv4, p);
    kept = [close(s), close(s), (s as dynamic).closeSync()];
    final more = List.generate(100, (i) => 'text $i');
    print('$kept ${more.length}');
  }
  server.kill();
}
