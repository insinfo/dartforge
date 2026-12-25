// A weak reference, or the key of an expando, in a message to another isolate:
// the copy keeps the link when the target is copied too.
import 'dart:isolate';
import 'dart:typed_data';

final keep = <Object>[];

List<Object> make() {
  final a = Object(), b = Object(), c = Uint8List(3);
  final loose = Uint8List(1), strong = Uint8List(2);
  final x = Expando<Object>(), y = Expando<Object>(), z = Expando<Object>();
  x[a] = b;
  y[b] = c;
  z[c] = a;
  final d = Object(), e = Object();
  x[d] = e;
  y[e] = d;
  keep.addAll([loose, d, e]);
  return [
    WeakReference(loose), WeakReference(strong), strong,
    x, y, z, a, WeakReference(b), WeakReference(c), WeakReference(d),
  ];
}

List<bool> inspect(List m) {
  final key = m[6] as Object;
  final b = (m[3] as Expando)[key];
  final c = b == null ? null : (m[4] as Expando)[b];
  final loose = (m[0] as WeakReference<Uint8List>).target;
  final d = (m[9] as WeakReference).target;
  return [
    loose != null,
    identical((m[1] as WeakReference<Uint8List>).target, m[2]),
    b != null && identical((m[7] as WeakReference).target, b),
    c != null && identical((m[8] as WeakReference).target, c),
    c != null && identical((m[5] as Expando)[c], key),
    d != null && (m[3] as Expando)[d] != null,
  ];
}

void send(SendPort p) => p.send(make());
void exit(SendPort p) => Isolate.exit(p, make());
void argument(List m) => (m.last as SendPort).send(inspect(m));

Future<void> main() async {
  final local = ReceivePort();
  final message = make();
  local.sendPort.send(message);
  final m = await local.first as List;
  print('self ${inspect(m)} ${identical(message[6], m[6])}');
  final remote = ReceivePort();
  await Isolate.spawn(send, remote.sendPort);
  print('send ${inspect(await remote.first as List)}');
  final spawn = ReceivePort();
  await Isolate.spawn(argument, [...message, spawn.sendPort]);
  print('spawn ${await spawn.first}');
  final last = ReceivePort();
  await Isolate.spawn(exit, last.sendPort);
  print('exit ${inspect(await last.first as List)}');
}
