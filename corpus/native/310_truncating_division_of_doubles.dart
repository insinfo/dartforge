// `~/` with a `double` on either side: `(a / b).truncate()`. A quotient that is
// not finite throws `UnsupportedError`; one out of the range of `int` saturates.
String t(Object? Function() f) {
  try {
    return '${f()}';
  } on UnsupportedError {
    return 'UnsupportedError';
  }
}

@pragma('vm:never-inline')
double id(double x) => x;

class Box {
  double d;
  num n;
  Box(this.d) : n = d;
}

const folded = [7.5 ~/ 2, 5 ~/ 2.5, 1e300 ~/ 1, -1e300 ~/ 0.5];

int counted(List<double> values, double by) {
  var s = 0;
  for (final v in values) {
    s += v ~/ by;
  }
  return s;
}

void main() {
  final values = [
    double.nan, double.infinity, double.negativeInfinity, 7.5, -7.5, 0.0, -0.0,
    9223372036854774784.0, 9223372036854775808.0, -9223372036854775808.0,
    -9223372036854777856.0, 1e300, -1e300, 5e-324, double.maxFinite, //
  ];
  for (final x in values) {
    final dynamic y = id(x);
    final num z = id(x);
    print([
      t(() => id(x) ~/ 1),
      t(() => id(x) ~/ id(2.0)),
      t(() => id(x) ~/ id(0.5)),
      t(() => id(x) ~/ id(-1.0)),
      t(() => 5 ~/ id(x)),
      t(() => 5.0 ~/ id(x)),
      t(() => y ~/ 2),
      t(() => z ~/ 2),
      t(() => 2 ~/ z),
      t(() => id(x) ~/ 0),
      t(() => id(x) ~/ y),
      t(() {
        double a = id(x);
        a = (a ~/ 1).toDouble();
        return a > 0;
      }),
      t(() {
        num a = id(x);
        a ~/= 1;
        return a;
      }),
      t(() {
        num a = 9;
        a ~/= id(x);
        return a;
      }),
      t(() {
        final b = Box(id(x));
        b.n ~/= id(0.25);
        return b.n;
      }),
      t(() {
        dynamic a = id(x);
        a ~/= id(3.0);
        return a;
      }),
    ]);
  }
  print(folded);
  print(counted([1.5, 2.5, 100.0], 0.5));
  print(t(() => counted([1.5, double.nan, 100.0], 0.5)));
  print(t(() => counted([1.5, 0.0, 100.0], 0.0)));
}
