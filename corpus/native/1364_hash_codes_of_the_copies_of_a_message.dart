// The copies of a message have identity hashes of their own, also when a table goes with them;
// a key can read its own table; and a `hashCode` that ends the isolate while its first message
// arrives makes the spawn fail (N231).
import 'dart:async';
import 'dart:collection';
import 'dart:isolate';

class Plain {}

class Named {
  Named(this.name);
  final String name;

  @override
  int get hashCode => name.hashCode;

  @override
  bool operator ==(Object other) => other is Named && other.name == name;
}

/// Its hash code is in the table that has it as a key.
class Reads {
  Reads(this.table, this.key);
  final Map<Object, int> table;
  final Object key;

  @override
  int get hashCode => table[key] ?? -1;

  @override
  bool operator ==(Object other) => identical(this, other);
}

/// Asked in the isolate `child`, ends it.
class Ends {
  Ends(this.how, this.port);
  final String how;
  final SendPort port;

  @override
  int get hashCode {
    if (Isolate.current.debugName == 'child') {
      switch (how) {
        case 'exit':
          Isolate.exit(port, 'the last message');
        case 'kill':
          Isolate.current.kill(priority: Isolate.immediate);
        case 'send':
          port.send('asked');
      }
    }
    return 1;
  }

  @override
  bool operator ==(Object other) => identical(this, other);
}

Future<Object?> received(Object? message) async {
  final port = ReceivePort();
  port.sendPort.send(message);
  return await port.first;
}

void child(Map<Ends, int> map) => map.keys.first.port.send('the child runs');

Future<void> main() async {
  final object = Plain();
  final hash = identityHashCode(object);
  for (final (name, table) in [
    ('none', null),
    ('empty HashMap', HashMap<String, int>()),
    ('HashMap', HashMap<Object, int>()..['a'] = 1..[Named('b')] = 2),
    ('two maps', [<Object, int>{Plain(): 1}, <Object, int>{Plain(): 2}]),
    ('named keys', [<Object, Object>{Named('a'): object}, <Object>{Named('a')}]),
    ('records', <Object, Object>{('a', 1): object}),
    ('identity map', Map<Object, int>.identity()..[object] = 1),
    ('identity set', Set<Object>.identity()..add(object)),
  ]) {
    final copies = [
      for (var i = 0; i < 3; i++) (await received([object, table]) as List)[0] as Object,
    ];
    final hashes = {hash, for (final copy in copies) identityHashCode(copy)};
    print('$name: ${hashes.length}');
  }

  for (final first in [true, false]) {
    final key = Plain();
    final map = <Object, int>{if (first) key: 7};
    final reads = Reads(map, key);
    map[reads] = 1;
    map[key] = 7;
    final copy = await received(map) as Map<Object, int>;
    final own = copy.keys.whereType<Reads>().single;
    print('${copy.length} ${copy[own.key]} ${own.hashCode} ${first ? copy[own] : ''}');
  }

  for (final how in ['send', 'exit', 'kill']) {
    final messages = <Object?>[];
    final port = RawReceivePort(messages.add);
    try {
      await Isolate.spawn(child, {Ends(how, port.sendPort): 1},
          debugName: 'child', onExit: port.sendPort, onError: port.sendPort);
      print('$how: spawned');
    } on IsolateSpawnException catch (e) {
      print('$how: $e');
    }
    await Future<void>.delayed(const Duration(milliseconds: 300));
    print('  $messages');
    port.close();
  }
}
