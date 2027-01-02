class Key {
  final int id;
  final String name;
  const Key(this.id, this.name);
  @override
  bool operator ==(Object other) => other is Key && other.id == id && other.name == name;
  bool same(Object other) => other is Key && other.id == id && other.name == name;
  bool sameKey(Key other) => other.id == id && other.name == name;
  bool isKey(Object other) => other is Key;
  @override
  int get hashCode => id;
}

@pragma('vm:never-inline')
int equal(Key a, Key b) => a == b ? 1 : 0;
@pragma('vm:never-inline')
int same(Key a, Key b) => a.same(b) ? 1 : 0;
@pragma('vm:never-inline')
int sameKey(Key a, Key b) => a.sameKey(b) ? 1 : 0;
@pragma('vm:never-inline')
int isKey(Key a, Object b) => a.isKey(b) ? 1 : 0;
@pragma('vm:never-inline')
int loop(List<Key> keys, Key key) {
  var n = 0;
  for (var i = 0; i < keys.length; i++) n += keys[i].id;
  return n;
}

void main() {
  final keys = [for (var i = 0; i < 6; i++) Key(i, 'k$i')];
  final a = keys[2], b = keys[3], c = Key(2, 'k2');
  var found = 0;
  void time(String name, int Function() body) {
    var best = 1 << 60;
    for (var k = 0; k < 9; k++) {
      final watch = Stopwatch()..start();
      for (var i = 0; i < 2000000; i++) found += body();
      if (watch.elapsedMicroseconds < best) best = watch.elapsedMicroseconds;
    }
    print('$name ${(best / 2000).toStringAsFixed(1)} ns');
  }

  time('nothing', () => 1);
  time('== different', () => equal(a, b));
  time('== equal', () => equal(a, c));
  time('== identical', () => equal(a, a));
  time('same different', () => same(a, b));
  time('same equal', () => same(a, c));
  time('sameKey different', () => sameKey(a, b));
  time('sameKey equal', () => sameKey(a, c));
  time('is', () => isKey(a, b));
  time('read six fields', () => loop(keys, a));
  print(found);
}
