// List<double> sorts: natural order and with a comparator; also strings in natural order.
void main() {
  var seed = 12345;
  int next() => seed = (seed * 1103515245 + 12345) & 0x7fffffff;
  final d = [for (var i = 0; i < 20000; i++) next() / 7];
  final s = [for (var i = 0; i < 20000; i++) 'item ${next() % 100000}'];
  var sum = 0.0;
  void time(String name, double Function() body) {
    body();
    var best = 1 << 60;
    for (var i = 0; i < 9; i++) {
      final w = Stopwatch()..start();
      sum += body();
      if (w.elapsedMicroseconds < best) best = w.elapsedMicroseconds;
    }
    print('$name $best us');
  }
  time('double plain', () => (List.of(d)..sort())[7]);
  time('double with', () => (List.of(d)..sort((a, b) => b.compareTo(a)))[7]);
  time('string plain', () => (List.of(s)..sort())[7].length * 1.0);
  time('string with', () => (List.of(s)..sort((a, b) => b.compareTo(a)))[7].length * 1.0);
  print(sum);
}
