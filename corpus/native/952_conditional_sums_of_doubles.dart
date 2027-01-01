// N240: `if (c) s += v` with doubles becomes `s += c ? v : -0.0`. What a sum that
// does not happen leaves untouched: the sign of a zero, a NaN with its bits, and
// the value of the variable seen by a closure or by an exception.
import 'dart:typed_data';

String show(double d) => '$d/${1 / d}';

@pragma('vm:never-inline')
double sumAbove(List<double> xs, double limit) {
  var s = 0.0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v > limit) s += v;
  }
  return s;
}

@pragma('vm:never-inline')
double fromNegativeZero(List<double> xs, double limit) {
  var s = -0.0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v > limit) s += v;
  }
  return s;
}

@pragma('vm:never-inline')
double subtractAbove(List<double> xs, double limit, bool negative) {
  var s = negative ? -0.0 : 0.0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v > limit) s -= v;
  }
  return s;
}

@pragma('vm:never-inline')
double reversed(List<double> xs, double limit) {
  var s = 1.0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v > limit) s = v - s;
  }
  return s;
}

@pragma('vm:never-inline')
double between(List<double> xs) {
  var s = 0.0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v case > 0.5 && < 80.5) s += v;
  }
  return s;
}

@pragma('vm:never-inline')
(double, double, double) threeWays(List<double> xs) {
  var a = 0.0, b = -0.0, c = 0.0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    if (v < 0) {
      a += v;
    } else if (v > 10) {
      b += v;
    } else {
      c -= v;
    }
  }
  return (a, b, c);
}

@pragma('vm:never-inline')
double twoTerms(List<double> xs, List<double> ys) {
  var s = -0.0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i], w = ys[i];
    if (v > 50) {
      s += v;
    } else if (w > 50) {
      s += w;
    }
  }
  return s;
}

@pragma('vm:never-inline')
double doubled(List<double> xs) {
  var s = 1.0;
  for (var i = 0; i < xs.length; i++) {
    if (xs[i] > 3) s += s;
  }
  return s;
}

@pragma('vm:never-inline')
double switched(List<double> xs) {
  var s = 0.0;
  for (var i = 0; i < xs.length; i++) {
    final v = xs[i];
    switch (i % 4) {
      case 0:
        s += v;
      case 1:
        s -= v;
      case 2:
        s += v;
      default:
    }
  }
  return s;
}

@pragma('vm:never-inline')
double onceFrom(double s, double v, bool c) {
  if (c) s += v;
  return s;
}

@pragma('vm:never-inline')
double onceMinus(double s, double v, bool c) {
  if (c) s -= v;
  return s;
}

/// The bits of the sum that starts at the double of `bits`.
@pragma('vm:never-inline')
String keepBits(int high, int low, bool c) {
  final data = ByteData(8)
    ..setUint32(0, high)
    ..setUint32(4, low);
  var s = data.getFloat64(0);
  for (var i = 0; i < 3; i++) {
    if (c && i == 1) s += 1.5;
  }
  data.setFloat64(0, s);
  return '${data.getUint32(0).toRadixString(16)} ${data.getUint32(4).toRadixString(16)}';
}

@pragma('vm:never-inline')
String seenByClosure(List<double> xs) {
  var s = 0.0;
  final seen = <double>[];
  void look() => seen.add(s);
  for (final v in xs) {
    if (v > 1) s += v;
    look();
  }
  return '$seen';
}

@pragma('vm:never-inline')
String seenByHandler(List<double> xs, int end) {
  var s = -0.0;
  try {
    for (var i = 0; i < end; i++) {
      final v = xs[i];
      if (v > 1) s += v;
    }
  } on RangeError {
    return 'stopped at ${show(s)}';
  }
  return show(s);
}

void main() {
  const inf = double.infinity, nan = double.nan;
  final lists = <String, List<double>>{
    'empty': [],
    'none': [-1, -2.5, 0, -0.0],
    'some': [1, 75.25, -3, 60.5, 0.25, 99],
    'zeros': [0, -0.0, 0, -0.0],
    'negative zeros': [-0.0, -0.0],
    'infinities': [inf, 1, -inf, 2],
    'nan': [1, nan, 60],
    'rounding': [1e16, 1, 1, -1e16, 0.1, 0.2],
  };
  lists.forEach((name, xs) {
    print('$name:');
    for (final limit in [0.5, -inf, nan, -1e300]) {
      print('  $limit ${show(sumAbove(xs, limit))} ${show(fromNegativeZero(xs, limit))}'
          ' ${show(subtractAbove(xs, limit, false))} ${show(subtractAbove(xs, limit, true))}'
          ' ${show(reversed(xs, limit))}');
    }
    final (a, b, c) = threeWays(xs);
    print('  ${show(between(xs))} | ${show(a)} ${show(b)} ${show(c)} | '
        '${show(twoTerms(xs, xs.reversed.toList()))} ${show(doubled(xs))} ${show(switched(xs))}');
    print('  ${seenByClosure(xs)} ${seenByHandler(xs, xs.length)} ${seenByHandler(xs, xs.length + 1)}');
  });
  for (final c in [false, true]) {
    for (final s in [0.0, -0.0, 1.5, inf, nan]) {
      for (final v in [0.0, -0.0, -1.5, -inf]) {
        print('$c $s $v: ${show(onceFrom(s, v, c))} ${show(onceMinus(s, v, c))}');
      }
    }
  }
  // Zeros, a quiet NaN with a payload, and a signalling one, whose bits only
  // stay when nothing is added.
  for (final (high, low) in [(0, 0), (0x80000000, 0), (0x7ff80000, 0x1234), (0x3ff00000, 1)]) {
    print('${keepBits(high, low, false)} ${keepBits(high, low, true)}');
  }
  print(keepBits(0x7ff00000, 0x1234, false));
  // Many elements: the loop is the one that the optimizer sees.
  final many = [for (var i = 0; i < 5000; i++) ((i * 37 + 11) % 100) - 20.0];
  final float = Float64List.fromList(many);
  for (final xs in [many, float]) {
    print('${sumAbove(xs, 50.5)} ${between(xs)} ${subtractAbove(xs, 0, true)} ${threeWays(xs)} ${switched(xs)}');
  }
}
