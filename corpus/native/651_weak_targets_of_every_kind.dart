// The target of a weak reference in a message, for each kind of object, alone and
// also sent, to the same isolate, to another one and at the exit of one.
import 'dart:async';
import 'dart:isolate';
import 'dart:typed_data';

enum Color { red, green }

class Node {
  final Object? value;
  WeakReference<Node>? back;
  Node(this.value);
  static int count() => 0;
  int method() => 1;
}

class Const {
  final int n;
  const Const(this.n);
}

int top() => 1;

final keep = <Object>[];

Map<String, Object> targets() {
  final n = Node('n');
  var captured = 1;
  return {
    'node': n,
    'constant': const Const(1),
    'created constant class': Const(2),
    'enum': Color.green,
    'function': top,
    'static': Node.count,
    'type': Node,
    'list': <int>[1],
    'fixed list': List<int>.filled(2, 0),
    'constant list': const [1, 2],
    'unmodifiable list': List<int>.unmodifiable([1]),
    'map': {'a': 1},
    'constant map': const {'a': 1},
    'set': {1},
    'bytes': Uint8List(2),
    'view': Uint8List.sublistView(Uint8List(4), 1),
    'byte data': ByteData(2),
    'unmodifiable view': Uint8List(2).asUnmodifiableView(),
    'date': DateTime.utc(2020),
    'duration': Duration(seconds: captured),
    'constant duration': Duration.zero,
    'buffer': StringBuffer('x'),
    'symbol': #x,
    'weak': WeakReference(n),
    'expando': Expando<int>(),
    'big': BigInt.from(captured),
  };
}

List<Object> message() {
  final all = targets();
  keep.add(all);
  return [
    {for (final e in all.entries) e.key: WeakReference(e.value)},
    [for (final o in all.values) WeakReference(o)],
    all,
  ];
}

String show(Object? m) {
  final [alone as Map, inOrder as List, strong as Map] = m as List;
  final same = <String>[];
  var i = 0;
  for (final MapEntry(:key, :value) in strong.entries) {
    final a = (alone[key] as WeakReference).target;
    final b = (inOrder[i++] as WeakReference).target;
    same.add('$key ${a == null ? null : identical(a, value)} ${identical(a, b)}');
  }
  return same.join('\n');
}

List<Object> weakOnly() {
  final all = targets();
  keep.add(all);
  return [for (final MapEntry(:key, :value) in all.entries) (key, WeakReference(value))];
}

String showWeakOnly(Object? m) => [
      for (final (String key, WeakReference<Object> w) in (m as List).cast<(String, WeakReference<Object>)>())
        '$key ${w.target != null}'
    ].join(', ');

void sends(SendPort p) {
  p.send(message());
  p.send(weakOnly());
}

void exits(SendPort p) => Isolate.exit(p, message());

void refused(SendPort p) {
  final port = ReceivePort();
  keep.add(port);
  for (final m in [
    WeakReference(port),
    () {
      final e = Expando<Object>();
      e[keep] = port;
      return [e];
    }(),
    () {
      final e = Expando<Object>();
      e[keep] = port;
      return [e, keep];
    }(),
  ]) {
    try {
      p.send(m);
      p.send('sent');
    } on ArgumentError {
      p.send('refused');
    }
  }
  port.close();
  final other = RawReceivePort();
  try {
    Isolate.exit(p, [WeakReference(other)]);
  } on ArgumentError {
    p.send('exit refused');
  }
  other.close();
}

Future<void> main() async {
  final self = ReceivePort();
  final it = StreamIterator(self);
  self.sendPort.send(message());
  await it.moveNext();
  print(show(it.current));
  self.sendPort.send(weakOnly());
  await it.moveNext();
  print(showWeakOnly(it.current));
  await Isolate.spawn(sends, self.sendPort);
  await it.moveNext();
  print(show(it.current));
  await it.moveNext();
  print(showWeakOnly(it.current));
  await Isolate.spawn(exits, self.sendPort);
  await it.moveNext();
  print(show(it.current));
  final done = ReceivePort();
  await Isolate.spawn(refused, self.sendPort, onExit: done.sendPort);
  await done.first;
  self.sendPort.send('end');
  while (await it.moveNext() && it.current != 'end') {
    print(it.current is String ? it.current : 'weak');
  }
  // A chain of objects that point back weakly, and one that is its own target.
  final a = Node('a'), b = Node(a);
  a.back = WeakReference(b);
  b.back = WeakReference(b);
  self.sendPort.send(b);
  await it.moveNext();
  final c = it.current as Node;
  print([identical(c.back!.target, c), identical((c.value as Node).back!.target, c), identical(c, b)]);
  self.sendPort.send(a);
  await it.moveNext();
  print((it.current as Node).back!.target == null);
  // The port is closed: nobody receives it.
  final closed = ReceivePort();
  closed.close();
  closed.sendPort.send(message());
  await Isolate.spawn(exits, closed.sendPort);
  final big = Expando<int>('big');
  final keys = [for (var i = 0; i < 2000; i++) Object()];
  for (var i = 0; i < keys.length; i++) big[keys[i]] = i;
  self.sendPort.send([big, keys.sublist(0, 1000)]);
  await it.moveNext();
  final [Expando<int> copy, List<Object> some] = it.current as List;
  print([for (var i = 0; i < some.length; i += 97) copy[some[i]]]);
  copy[some[0]] = null;
  copy[some[1]] = 7;
  print([copy[some[0]], copy[some[1]], big[keys[1]], copy.name]);
  self.close();
}
