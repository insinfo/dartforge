// Time of the conversion of a dynamic value to each core type: a loop over 1000 values, 21 samples, least time.
const int N = 1000, rounds = 400;
final List<dynamic> ints = [for (var i = 0; i < N; i++) i * 7 - 300];
final List<dynamic> big = [for (var i = 0; i < N; i++) i * 4294967296 + 5];
final List<dynamic> doubles = [for (var i = 0; i < N; i++) i + 0.25];
final List<dynamic> strings = [for (var i = 0; i < N; i++) 's$i'];
final List<dynamic> bools = [for (var i = 0; i < N; i++) i % 3 == 0];
final List<dynamic> some = [for (var i = 0; i < N; i++) i % 4 == 0 ? null : i];
final List<dynamic> texts = [for (var i = 0; i < N; i++) i % 4 == 0 ? null : 't$i'];

void time(String name, int Function() body) {
  var best = 1 << 50, sum = 0;
  for (var i = 0; i < 21; i++) {
    final w = Stopwatch()..start();
    for (var r = 0; r < rounds; r++) sum = (sum + body()) & 0xFFFFFF;
    final t = w.elapsedMicroseconds;
    if (t < best) best = t;
  }
  print('$name ${best * 1000000 ~/ (N * rounds)} $sum');
}

class Animal { int feed(covariant num amount) => 1; }
class Cat extends Animal { int seen = 0; @override int feed(int amount) => seen = amount & 3; }
class Dog extends Animal { int seen = 0; @override int feed(int amount) => seen = amount & 1; }

int asInt(List<dynamic> l) { var s = 0; for (var i = 0; i < l.length; i++) { final int x = l[i] as int; s = (s + (x & 7)); } return s; }
int asNum(List<dynamic> l) { var s = 0; for (var i = 0; i < l.length; i++) { final num x = l[i] as num; if (x > 5) s++; } return s; }
int asDouble(List<dynamic> l) { var s = 0; for (var i = 0; i < l.length; i++) { final double x = l[i] as double; if (x > 5.5) s++; } return s; }
int asString(List<dynamic> l) { var s = 0; for (var i = 0; i < l.length; i++) { final String x = l[i] as String; s += x.length; } return s; }
int asBool(List<dynamic> l) { var s = 0; for (var i = 0; i < l.length; i++) { final bool x = l[i] as bool; if (x) s++; } return s; }
int asIntQ(List<dynamic> l) { var s = 0; for (var i = 0; i < l.length; i++) { final int? x = l[i] as int?; if (x != null) s += x & 7; } return s; }
int asStringQ(List<dynamic> l) { var s = 0; for (var i = 0; i < l.length; i++) { final String? x = l[i] as String?; if (x != null) s += x.length; } return s; }
int implicitInt(List<dynamic> l) { var s = 0; for (var i = 0; i < l.length; i++) { int x = l[i]; s = (s + (x & 7)); } return s; }
int mixed(List<dynamic> a, List<dynamic> b, List<dynamic> c) { var s = 0; for (var i = 0; i < a.length; i++) { s += (a[i] as int) & 7; s += (b[i] as String).length; if (c[i] as bool) s++; } return s; }
int covariantInt(List<Animal> a, List<dynamic> l) { var s = 0; for (var i = 0; i < l.length; i++) { s += a[i & 1].feed(ints[i] as num); } return s; }

void main() {
  time('int', () => asInt(ints));
  time('int_beyond_32_bits', () => asInt(big));
  time('num', () => asNum(ints));
  time('num_fractions', () => asNum(doubles));
  time('double', () => asDouble(doubles));
  time('String', () => asString(strings));
  time('bool', () => asBool(bools));
  time('int?', () => asIntQ(some));
  time('String?', () => asStringQ(texts));
  time('implicit_int', () => implicitInt(ints));
  time('three_types', () => mixed(ints, strings, bools));
  final animals = <Animal>[Cat(), Dog()];
  time('covariant', () => covariantInt(animals, ints));
}
