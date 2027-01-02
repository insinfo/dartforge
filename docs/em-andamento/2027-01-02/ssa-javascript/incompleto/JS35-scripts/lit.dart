// Collection literals in statements: nanoseconds per literal.
class Item {
  final int v;
  final String name;
  Item(this.v, this.name);
}

List<Item> filter(List<Item> l, int k) => [for (final x in l) if (x.v > k) x];
List<int> values(Iterable<Item> l) => [for (final x in l) x.v];
List<int> counted(int n) {
  final out = [for (var i = 0; i < n; i++) i * 2];
  return out;
}

List<Item> joined(List<Item> a, Item b) => [...a, b];
Set<int> distinct(List<Item> l) => {for (final x in l) x.v & 7};
Map<int, Item> indexed(List<Item> l) {
  return {for (final x in l) x.v: x};
}

int sum(List<int> xs) => xs.length + xs.first;
int argument(List<Item> l) => sum([for (final x in l) x.v]);

int sink = 0;

double time(int reps, void Function() f) {
  final w = Stopwatch()..start();
  for (var i = 0; i < reps; i++) f();
  return w.elapsedMicroseconds * 1000 / reps;
}

void main() {
  for (final n in [3, 30, 1000]) {
    final l = [for (var i = 0; i < n; i++) Item(i, 'n$i')];
    final k = n ~/ 2;
    final cases = <String, void Function()>{
      'filter': () => sink += filter(l, k).length,
      'values': () => sink += values(l).length,
      'counted': () => sink += counted(n).length,
      'joined': () => sink += joined(l, l[0]).length,
      'distinct': () => sink += distinct(l).length,
      'indexed': () => sink += indexed(l).length,
      'argument': () => sink += argument(l),
    };
    final reps = 6000000 ~/ (n + 10);
    cases.forEach((name, f) {
      time(reps ~/ 4, f);
      var best = double.infinity;
      for (var r = 0; r < 5; r++) {
        final t = time(reps ~/ (name == 'indexed' || name == 'distinct' ? 20 : 5), f);
        if (t < best) best = t;
      }
      print('$name $n ${best.toStringAsFixed(1)}');
    });
  }
  if (sink == 0) print('none');
}
