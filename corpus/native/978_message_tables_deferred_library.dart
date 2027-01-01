// The ports are only reached through a deferred library.
import 'dart:isolate' deferred as isolates;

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

void main() async {
  await isolates.loadLibrary();
  final port = isolates.RawReceivePort();
  port.handler = (Object? message) {
    print('deferred: ${(message as Tables).check()}');
    port.close();
  };
  port.sendPort.send(Tables());
}
