// An uncaught error that holds tables, for the `onError` port.
import 'dart:isolate';

class Key {
  final int id;
  Key(this.id);
}

/// A map and a set whose keys have no hash code of their own: the copy has to make their indices again.
class Tables {
  final Map<Key, int> map = {for (var i = 0; i < 40; i++) Key(i): i};
  final Set<Key> set = {for (var i = 0; i < 40; i++) Key(i)};
  late final List<Key> keys = [...map.keys, ...set];
  Tables() {
    keys.length;
  }

  String check() {
    var found = 0;
    for (final key in keys) {
      if (map[key] == key.id) found++;
      if (set.contains(key)) found++;
    }
    final again = map.length + set.length;
    map[keys[3]] = 3;
    set.add(keys[43]);
    final removed = map.remove(keys[5]) == 5 && set.remove(keys[45]);
    return '$found of ${keys.length}, ${map.length + set.length + 2 == again}, $removed';
  }
}

class Failure implements Exception {
  final Tables tables;
  Failure(this.tables);
  @override
  String toString() => 'Failure: ${tables.check()}';
}

void entry(Tables tables) => throw Failure(tables);

void main() async {
  final port = RawReceivePort();
  port.handler = (Object? message) {
    final [Object? error, Object? trace] = message as List;
    print('on error: $error, ${trace is String}');
    port.close();
  };
  await Isolate.spawn(entry, Tables(), onError: port.sendPort);
}
