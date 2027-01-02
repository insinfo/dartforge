class Key {
  final int id;
  final String name;
  const Key(this.id, this.name);
  @override
  bool operator ==(Object other) => other is Key && other.id == id && other.name == name;
  @override
  int get hashCode => id;
}

@pragma('vm:never-inline')
bool find(List<Key> keys, Key key) {
  for (var i = 0; i < keys.length; i++) {
    if (keys[i] == key) return true;
  }
  return false;
}

void main() {
  final keys = [for (var i = 0; i < 6; i++) Key(i, 'k$i')];
  final map = {for (final k in keys) k: k.id};
  var found = 0;
  void time(String name, int Function(int i) body) {
    final watch = Stopwatch()..start();
    for (var i = 0; i < 20000000; i++) {
      found += body(i % 6);
    }
    print('$name ${(watch.elapsedMicroseconds / 20000).toStringAsFixed(1)} ns');
  }

  time('loop', (i) => find(keys, keys[i]) ? 1 : 0);
  time('contains', (i) => keys.contains(keys[i]) ? 1 : 0);
  time('map', (i) => map[Key(i, 'k')] ?? 1);
  print(found);
}
