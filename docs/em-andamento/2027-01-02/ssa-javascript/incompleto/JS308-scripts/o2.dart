int mod(List<int> xs, int k) { var n = 0; for (final x in xs) { if (x % k == 0) n++; } return n; }
int tdiv(List<int> xs, int k) { var n = 0; for (final x in xs) { n += x ~/ k; } return n; }
int shl(List<int> xs, int k) { var n = 0; for (final x in xs) { n ^= x << k; } return n; }
int shr(List<int> xs, int k) { var n = 0; for (final x in xs) { n ^= x >> k; } return n; }
int toi(List<double> xs) { var n = 0; for (final x in xs) { n += x.toInt(); } return n; }
int flo(List<double> xs) { var n = 0; for (final x in xs) { n += x.floor(); } return n; }
int cmp(List<int> xs, int k) { var n = 0; for (final x in xs) { n += x.compareTo(k); } return n; }
int cla(List<int> xs, int k) { var n = 0; for (final x in xs) { n += x.clamp(3, k); } return n; }
int abv(List<int> xs, int k) { var n = 0; for (final x in xs) { n += (x - k).abs(); } return n; }
double dmod(List<double> xs, double k) { var n = 0.0; for (final x in xs) { n += x % k; } return n; }
int sub(String s, int k) { var n = 0; for (var i = 0; i + k < s.length; i++) { n += s.substring(i, i + k).length; } return n; }
void time(String name, num Function() f) {
  num v = 0;
  for (var i = 0; i < 60; i++) v = f();
  var best = 1 << 30;
  for (var k = 0; k < 4; k++) {
    final w = Stopwatch()..start();
    for (var i = 0; i < 100; i++) v = f();
    final t = w.elapsedMicroseconds;
    if (t < best) best = t;
  }
  print('$name $v $best');
}

void main() {
  final late = DateTime.now().year > 3000;
  final xs = [for (var i = 0; i < 100000; i++) i * 7 & 0xffff];
  final ds = [for (var i = 0; i < 100000; i++) (i * 7 & 0xffff) + 0.5];
  final k = late ? 3 : 7;
  final s = 'abcdefghij' * 5000;
  time('mod', () => mod(xs, k));
  time('tdiv', () => tdiv(xs, k));
  time('shl', () => shl(xs, k));
  time('shr', () => shr(xs, k));
  time('toi', () => toi(ds));
  time('flo', () => flo(ds));
  time('cmp', () => cmp(xs, k));
  time('cla', () => cla(xs, k * 100));
  time('abv', () => abv(xs, k));
  time('dmod', () => dmod(ds, k + 0.5));
  time('sub', () => sub(s, k));
  print('DONE');
}
