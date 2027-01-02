class Key {
  final int id;
  final String name;
  const Key(this.id, this.name);
  @override
  bool operator ==(Object other) => other is Key && other.id == id && other.name == name;
  bool same(Object other) => other is Key && other.id == id && other.name == name;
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

@pragma('vm:never-inline')
bool findSame(List<Key> keys, Key key) {
  for (var i = 0; i < keys.length; i++) {
    if (keys[i].same(key)) return true;
  }
  return false;
}

void main() {
  final keys = [for (var i = 0; i < 6; i++) Key(i, 'k$i')];
  var found = 0;
  void time(String name, int Function(int i) body) {
    var best = 1 << 60;
    for (var k = 0; k < 9; k++) {
      final watch = Stopwatch()..start();
      for (var i = 0; i < 2000000; i++) found += body(i % 6);
      if (watch.elapsedMicroseconds < best) best = watch.elapsedMicroseconds;
    }
    print('$name ${(best / 2000).toStringAsFixed(1)} ns');
  }

  time('==', (i) => find(keys, keys[i]) ? 1 : 0);
  time('a method', (i) => findSame(keys, keys[i]) ? 1 : 0);
  print(found);
}
