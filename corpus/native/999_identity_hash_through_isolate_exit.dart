// The objects of the last message of `Isolate.exit`, also the result of `Isolate.run`,
// are moved and keep their identity hash; a message copies them.
import 'dart:isolate';
import 'dart:typed_data';

class Box {
  List<Object> all = [];
  List<int> hashes = [];
  Map<Object, int> byIdentity = Map.identity();
}

enum Color { red }

Box make() {
  final box = Box();
  box.all = [
    Object(), Box(), [1], const [2], {3}, {4: 4}, Uint8List(3), Uint8List(600000), //
    List<int>.filled(70000, 1), () => 1, (1, 'b'), 1.5, 1 << 62, 'text', StringBuffer(), Color.red, int, #a,
  ];
  for (final o in box.all) {
    if (o is! Record) box.byIdentity[o] = identityHashCode(o);
    box.hashes.add(o is Record ? 0 : identityHashCode(o));
  }
  return box;
}

void entry(SendPort port) => Isolate.exit(port, make());

class Key {
  @override
  int get hashCode {
    print('hash');
    return 1;
  }

  @override
  bool operator ==(Object other) => other is Key;
}

void withKey(SendPort port) {
  final key = Key();
  Isolate.exit(port, (key, identityHashCode(key), {key: 1}));
}

List<bool> same(Box box) => [
      for (var i = 0; i < box.all.length; i++)
        box.all[i] is Record || identityHashCode(box.all[i]) == box.hashes[i] && box.byIdentity[box.all[i]] == box.hashes[i],
    ];

Future<void> main() async {
  final port = ReceivePort();
  await Isolate.spawn(entry, port.sendPort);
  print(same(await port.first as Box));
  print(same(await Isolate.run(make)));

  // No hash code of the program runs for a message that is moved.
  final moved = ReceivePort();
  await Isolate.spawn(withKey, moved.sendPort);
  final (Key key, int hash, Map<Key, int> map) = await moved.first as (Key, int, Map<Key, int>);
  print('received');
  print('${map[key]} ${identityHashCode(key) == hash}');

  // A copy is another object.
  final box = make(), copies = ReceivePort()..sendPort.send(box);
  final copy = await copies.first as Box;
  print([
    for (final i in [0, 1, 2, 4, 5, 6, 7, 8]) identityHashCode(copy.all[i]) != box.hashes[i]
  ]);

  // Objects of many isolates together.
  final boxes = [for (var i = 0; i < 20; i++) await Isolate.run(() => Object()..hashCode)];
  print({for (final b in boxes) b.hashCode}.length > 18);
}
