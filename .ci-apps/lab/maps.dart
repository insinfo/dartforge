// Maps and sets with text keys, and runtimeType: the least time of the batches, in ns for each operation.
int sink = 0;

void measure(String name, int count, void Function() f) {
  var turns = 1;
  var best = double.infinity;
  for (var round = 0; round < 9; round++) {
    final w = Stopwatch()..start();
    for (var i = 0; i < turns; i++) f();
    final t = w.elapsedMicroseconds;
    if (t < 12000) {
      turns *= t < 2000 ? 4 : 2;
      round = -1;
      continue;
    }
    final each = t * 1000 / (turns * count);
    if (each < best) best = each;
  }
  print('$name(RunTime): ${best.toStringAsFixed(2)} ns.');
}

class Point {
  Point(this.x);
  final int x;
}

class Pair<T> {
  Pair(this.x);
  final T x;
}

/// The same texts built again: they are not the same object in the engine.
List<String> again(List<String> v) => [for (final s in v) String.fromCharCodes(s.codeUnits)];

void main() {
  for (final n in [8, 200, 20000]) {
    final keys = [for (var i = 0; i < n; i++) 'key number $i'];
    final other = again(keys);
    final words = [for (var i = 0; i < n * 4; i++) keys[(i * 7919) % n]];
    final full = {for (final k in keys) k: 1};
    final Map<Object?, int> loose = {for (final k in keys) k: 1};
    final set = keys.toSet();
    measure('insert$n', n, () {
      final m = <String, int>{};
      for (var i = 0; i < n; i++) m[keys[i]] = i;
      sink += m.length;
    });
    measure('literal$n', n, () {
      sink += {for (final k in keys) k: 1}.length;
    });
    measure('get$n', n, () {
      var s = 0;
      for (var i = 0; i < n; i++) s += full[keys[i]]!;
      sink += s;
    });
    measure('getOther$n', n, () {
      var s = 0;
      for (var i = 0; i < n; i++) s += full[other[i]]!;
      sink += s;
    });
    measure('getNew$n', n, () {
      var s = 0;
      for (var i = 0; i < n; i++) s += full['key number $i']!;
      sink += s;
    });
    measure('miss$n', n, () {
      for (var i = 0; i < n; i++) if (full['no $i'] == null) sink++;
    });
    measure('getObject$n', n, () {
      var s = 0;
      for (var i = 0; i < n; i++) s += loose[keys[i]]!;
      sink += s;
    });
    measure('contains$n', n, () {
      for (var i = 0; i < n; i++) if (full.containsKey(keys[i])) sink++;
    });
    measure('count$n', words.length, () {
      final m = <String, int>{};
      for (final w in words) m[w] = (m[w] ?? 0) + 1;
      sink += m.length;
    });
    measure('update$n', words.length, () {
      final m = <String, int>{};
      for (final w in words) m.update(w, (v) => v + 1, ifAbsent: () => 1);
      sink += m.length;
    });
    measure('ifAbsent$n', words.length, () {
      final m = <String, List<int>>{};
      for (final w in words) m.putIfAbsent(w, () => []).add(1);
      sink += m.length;
    });
    measure('remove$n', n, () {
      final m = {...full};
      for (var i = 0; i < n; i++) m.remove(keys[i]);
      sink += m.length;
    });
    measure('forEach$n', n, () => full.forEach((k, v) => sink += v));
    measure('keys$n', n, () {
      for (final k in full.keys) sink += k.length;
    });
    measure('entries$n', n, () {
      for (final e in full.entries) sink += e.value;
    });
    measure('setAdd$n', n, () => sink += {...keys}.length);
    measure('setContains$n', n, () {
      for (var i = 0; i < n; i++) if (set.contains(keys[i])) sink++;
    });
    measure('setObject$n', n, () {
      final s = <Object?>{};
      for (var i = 0; i < n; i++) s.add(keys[i]);
      sink += s.length;
    });
  }
  final values = <String, List<Object>>{
    'ints': [for (var i = 0; i < 64; i++) i], 'texts': [for (var i = 0; i < 64; i++) 't$i'],
    'points': [for (var i = 0; i < 64; i++) Point(i)],
    'pairs': [for (var i = 0; i < 64; i++) i.isEven ? Pair<int>(i) : Pair<String>('$i')],
    'lists': [for (var i = 0; i < 64; i++) <int>[i]],
    'mixed': [for (var i = 0; i < 64; i++) [i, 't$i', Point(i), Pair<int>(i), <int>[i], i.isEven, i / 3][i % 7]],
  };
  values.forEach((name, v) {
    final last = v.last;
    measure('type_$name', 64, () {
      for (final x in v) if (x.runtimeType == Point) sink++;
    });
    measure('sameType_$name', 64, () {
      for (final x in v) if (x.runtimeType == last.runtimeType) sink++;
    });
  });
  print('@@DONE ${sink > 0}');
}
