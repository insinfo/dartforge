// vm-wrong: when the hash code of a key changes the table that a message makes again, the VM 3.6.2 and 3.14.5 lose that key (UP127)
// A hash code of the program that throws, or that changes its table, while the
// tables of a message are indexed: the error is an uncaught one of the isolate
// that receives, the message is not delivered and the port goes on; a changed
// table keeps the change and all its keys. Only a `Map` and a `Set` without
// functions of their own ask the hash codes again (N231).
import 'dart:async';
import 'dart:collection';
import 'dart:isolate';

bool fail = false;
bool change = false;

class Failing {
  final int n;
  Failing(this.n);
  int get hashCode {
    if (n == 2 && (fail || Isolate.current.debugName == 'child')) {
      throw StateError('hash of $n');
    }
    return n;
  }

  bool operator ==(Object o) => o is Failing && o.n == n;
}

class Changing {
  final int n;
  final Object table;
  Changing(this.n, this.table);
  int get hashCode {
    if (change && n == 1) {
      switch (table) {
        case Map<Object?, int> m:
          m['new'] = 7;
          m.remove('old');
        case Set<Object?> s:
          s.add('new');
          s.remove('old');
      }
    }
    return n;
  }

  bool operator ==(Object o) => identical(this, o);
}

bool equals(Object? a, Object? b) => a == b;
int hash(Object? a) => a.hashCode;

List<(String, Object)> tables() => [
      ('Map', <Object?, int>{}),
      ('HashMap', HashMap<Object?, int>()),
      (
        'LinkedHashMap custom',
        LinkedHashMap<Object?, int>(equals: equals, hashCode: hash)
      ),
      ('HashMap custom', HashMap<Object?, int>(equals: equals, hashCode: hash)),
      ('Set', <Object?>{}),
      ('HashSet', HashSet<Object?>()),
      (
        'LinkedHashSet custom',
        LinkedHashSet<Object?>(equals: equals, hashCode: hash)
      ),
      ('HashSet custom', HashSet<Object?>(equals: equals, hashCode: hash)),
    ];

void put(Object table, Object? key) => switch (table) {
      Map<Object?, int> m => m[key] = 1,
      Set<Object?> s => s.add(key),
      _ => throw table,
    };

void describe(Object? table) {
  final (Iterable<Object?> keys, bool Function(Object?) has) = switch (table) {
    Map<Object?, int> m => (m.keys, m.containsKey),
    Set<Object?> s => (s, s.contains),
    _ => throw '$table',
  };
  final names = [
    for (final k in keys)
      switch (k) { Failing f => '${f.n}', Changing c => '${c.n}', _ => '$k' }
  ]..sort();
  print('  $names ${keys.length} ${keys.every(has)}');
}

Future<void> send(Object table, void Function(bool) set) async {
  final port = ReceivePort();
  final done = Completer<void>();
  port.listen((m) {
    set(false);
    if (m is List) {
      describe(m[0]);
    } else {
      print('  $m');
      if (m == 'after') done.complete();
    }
    set(m == 'before');
  });
  port.sendPort
    ..send('before')
    ..send([table])
    ..send('after');
  await done.future;
  // The error, if there is one, comes after the messages.
  await Future<void>.delayed(const Duration(milliseconds: 20));
  port.close();
}

void child(Object? message) {
  print('  the child runs');
}

Future<void> main() async {
  Isolate.current.setErrorsFatal(false);
  final errors = RawReceivePort();
  errors.handler = (Object? e) => print('  error: ${(e as List)[0]}');
  Isolate.current.addErrorListener(errors.sendPort);
  for (final (name, table) in tables()) {
    print('$name: throws');
    for (var i = 0; i < 4; i++) {
      put(table, Failing(i));
    }
    await send(table, (on) => fail = on);
    describe(table);
  }
  for (final (name, table) in tables()) {
    print('$name: changes');
    put(table, 'old');
    for (var i = 0; i < 4; i++) {
      put(table, Changing(i, table));
    }
    await send(table, (on) => change = on);
    describe(table);
  }
  // An isolate whose argument or entry point does not arrive is not created.
  for (final map in [<Failing, int>{}, HashMap<Failing, int>()]) {
    map[Failing(2)] = 1;
    for (final (entry, argument) in <(void Function(Object?), Object?)>[
      (child, map),
      ((_) => print('  the child has ${map.length}'), null),
    ]) {
      print('spawn: throws');
      final port = RawReceivePort((Object? m) => print('  $m'));
      try {
        await Isolate.spawn(entry, argument,
            debugName: 'child', onExit: port.sendPort, onError: port.sendPort);
        await Future<void>.delayed(const Duration(milliseconds: 300));
      } on IsolateSpawnException catch (e) {
        print('  $e');
      }
      port.close();
    }
  }
  errors.close();
}
