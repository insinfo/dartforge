// What does not count as copied for a weak link of a message: constants and the
// objects that the isolates share; and the lookups of an expando after the copy.
import 'dart:isolate';
import 'dart:typed_data';

class Key {
  const Key();
}

List<Object> make() {
  final map = Expando<Object>();
  const key = Key();
  map[key] = 'constant';
  final live = Object();
  map[live] = String.fromCharCodes([111, 107]);
  return [map, key, live, WeakReference(key), WeakReference(const Object())];
}

List<Object?> read(List m) {
  final map = m.first as Expando;
  return [
    map[m[1]], map[m[2]], identical((m[3] as WeakReference).target, m[1]),
    (m[4] as WeakReference).target != null,
  ];
}

void send(SendPort p) => p.send(make());
void exit(SendPort p) => Isolate.exit(p, make());

Future<void> main() async {
  for (final key in <Object>['abc', 42, 1.5]) {
    final expando = Expando<int>();
    bool weak = false, set = false, get = false;
    try { WeakReference(key); } on ArgumentError { weak = true; }
    try { expando[key] = 1; } on ArgumentError { set = true; }
    try { expando[key]; } on ArgumentError { get = true; }
    print('rejected $key $weak $set $get');
  }
  final local = ReceivePort();
  local.sendPort.send(make());
  print('self ${read(await local.first as List)}');
  final remote = ReceivePort();
  await Isolate.spawn(send, remote.sendPort);
  print('send ${read(await remote.first as List)}');
  final last = ReceivePort();
  await Isolate.spawn(exit, last.sendPort);
  print('exit ${read(await last.first as List)}');
  final shared = ReceivePort();
  final values = <Object>[
    shared.sendPort, Capability(), Float32x4.splat(1), RegExp('x'),
    StackTrace.current, StackTrace.fromString('text'), int,
  ];
  shared.sendPort.send([values, [for (final value in values) WeakReference(value)]]);
  final pair = await shared.first as List;
  final links = pair.last as List;
  print('forwarded ${[for (final w in links) (w as WeakReference).target != null]}');
  final many = ReceivePort();
  final map = Expando<int>();
  final keys = List.generate(50, (_) => Object());
  for (int i = 0; i < keys.length; i++) {
    map[keys[i]] = i;
  }
  many.sendPort.send([map, keys]);
  final m = await many.first as List;
  final copy = m.first as Expando;
  final copiedKeys = m.last as List;
  int found = 0;
  for (int i = 0; i < copiedKeys.length; i++) {
    if (copy[copiedKeys[i]] == i) found++;
  }
  print('rehash $found');
}
