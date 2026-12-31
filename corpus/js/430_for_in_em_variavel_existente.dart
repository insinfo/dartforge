// prod-follows-dart2js: the class of a list is `JSArray` in its text.
// The iterable of a `for`-`in` is inferred in the context of what receives each
// element: an existing local (with its promoted type), a field, a setter — also
// one without a getter — or a pattern.
double gd = 0;
List<int>? gl;
set only(List<num> v) {
  print('${v.runtimeType}');
}

class C {
  double f = 0;
  static double s = 0;
  void m() {
    for (f in [1]) {
      print(f + .5);
    }
    for (s in [2]) {
      print(s + .5);
    }
  }

  double g = 0;
  set p(double v) {
    print('p${v + .25}');
  }

  void n() {
    for (p in [4]) {}
    for (final x in [5]) {
      p = x + .5;
    }
  }
}

Stream<T> st<T>(List<T> l) async* {
  print('$T');
  yield* Stream.fromIterable(l);
}

void main() async {
  double x;
  for (x in [1, 2]) {
    print(x + .5);
  }
  List<String> l;
  for (l in [[]]) {
    print(l.runtimeType);
  }
  for (gd in [1]) {
    print(gd + .5);
  }
  for (gl in [[]]) {
    print(gl.runtimeType);
  }
  for (only in [
    [],
    [1]
  ]) {}
  C().m();
  C().n();
  for (var (double a, List<String> b) in [(1, [])]) {
    print('${a + .5} ${b.runtimeType}');
  }
  for (final [double a] in [
    [1]
  ]) {
    print(a + .5);
  }
  for (final (double a) in [1]) {
    print(a + .5);
  }
  await for (x in st([1.0])) {
    print(x + .5);
  }
  num y;
  await for (y in st([1])) {
    print(y + .5);
  }
  await for (var (num a, _) in st([(1, 2)])) {
    print(a + .5);
  }
  print([
    for (x in [7]) x + .5
  ]);
  print([
    for (var (double a, _) in [(8, 9)]) a + .5
  ]);
  num z = 0;
  z = 1.5;
  if (z is double) {
    for (z in [3]) {
      print(z + .5);
    }
  }
  // A `dynamic` element is converted to the declared type of the variable, not
  // to the promoted one.
  Object s = 'a';
  if (s is String) {
    print(s.length);
    for (s in <dynamic>[1, 'b']) {
      print(s);
    }
  }
}
