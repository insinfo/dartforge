// Mirror programs: the same computation with and without the abstractions of the
// language. A compiler that removes them gives both forms the same code
// (docs/ROTEIRO-OTIMIZACAO-AVANCADA.md).
class Point {
  final double x;
  final double y;
  Point(this.x, this.y);
  Point operator +(Point other) => Point(x + other.x, y + other.y);
  double get sum => x + y;
}

@pragma('vm:never-inline')
@pragma('dart2js:never-inline')
double viaPoints(double a, double b) {
  final p1 = Point(a, b);
  final p2 = Point(10, 20);
  final p3 = p1 + p2;
  return p3.sum;
}

@pragma('vm:never-inline')
@pragma('dart2js:never-inline')
int sumLoop(int n) {
  var acc = 0;
  for (var i = 0; i < n; i++) {
    acc += i;
  }
  return acc;
}

@pragma('vm:never-inline')
@pragma('dart2js:never-inline')
int pipeline(List<int> xs) =>
    xs.where((v) => v > 0).map((v) => v * 3).fold<int>(0, (s, v) => s + v);

@pragma('vm:never-inline')
@pragma('dart2js:never-inline')
int manual(List<int> xs) {
  var s = 0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v > 0) s += v * 3;
  }
  return s;
}

Point? last;

@pragma('vm:never-inline')
@pragma('dart2js:never-inline')
double partial(double a, double b, bool keep) {
  final p = Point(a, b);
  if (keep) last = p;
  return p.x + p.y;
}

void main(List<String> args) {
  final n = args.length + 5;
  final xs = List<int>.generate(n * 10, (i) => i.isEven ? i : -i);
  print(viaPoints(n.toDouble(), 2.5));
  print(sumLoop(n));
  print(pipeline(xs));
  print(manual(xs));
  print(partial(n.toDouble(), 1.0, n > 100));
  print(last?.x);
}
