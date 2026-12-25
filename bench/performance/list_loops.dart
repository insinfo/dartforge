// Loops over typed lists, views, core lists, SIMD, bytes and text, in ns per
// element: `list_loops <rounds>` prints one "name ns" per line. Measured and
// compared by scripts/bench-list-loops.py.
import 'dart:typed_data';

const n = 1 << 14;
Object? sink;

@pragma('vm:never-inline')
double f64Sum(Float64List l) {
  var s = 0.0;
  for (var i = 0; i < l.length; i++) {
    s += l[i];
  }
  return s;
}

@pragma('vm:never-inline')
void f64Add(Float64List a, Float64List b, Float64List c) {
  for (var i = 0; i < a.length; i++) {
    a[i] = b[i] + c[i];
  }
}

@pragma('vm:never-inline')
int i32Sum(Int32List l) {
  var s = 0;
  for (var i = 0; i < l.length; i++) {
    s += l[i];
  }
  return s;
}

@pragma('vm:never-inline')
int u8Sum(Uint8List l) {
  var s = 0;
  for (var i = 0; i < l.length; i++) {
    s += l[i];
  }
  return s;
}

@pragma('vm:never-inline')
int u8While(Uint8List l) {
  var s = 0, i = 0;
  while (i < l.length) {
    s = (s * 31 + l[i]) & 0xffffff;
    i++;
  }
  return s;
}

@pragma('vm:never-inline')
int u8Neighbours(Uint8List l) {
  var s = 0;
  final n = l.length;
  for (var i = 1; i < n; i++) {
    s += l[i] ^ l[i - 1];
  }
  return s;
}

@pragma('vm:never-inline')
double viewSum(Float64List l) {
  var s = 0.0;
  for (var i = 0; i < l.length; i++) {
    s += l[i];
  }
  return s;
}

@pragma('vm:never-inline')
int coreInt(List<int> l) {
  var s = 0;
  for (var i = 0; i < l.length; i++) {
    s += l[i];
  }
  return s;
}

@pragma('vm:never-inline')
double coreDouble(List<double> l) {
  var s = 0.0;
  for (var i = 0; i < l.length; i++) {
    s += l[i];
  }
  return s;
}

@pragma('vm:never-inline')
void coreWrite(List<int> l) {
  for (var i = 0; i < l.length; i++) {
    l[i] = i & 255;
  }
}

@pragma('vm:never-inline')
Float32x4 simdSum(Float32x4List a, Float32x4List b) {
  var s = Float32x4.zero();
  for (var i = 0; i < a.length; i++) {
    s += a[i] * b[i];
  }
  return s;
}

/// The bounds are not proved before the loop, since `b` is one shorter: each
/// access has its test.
@pragma('vm:never-inline')
Float32x4 simdShorter(Float32x4List a, Float32x4List b) {
  var s = Float32x4.zero();
  for (var i = 0; i < a.length; i++) {
    if (i == b.length) break;
    s += a[i] * b[i];
  }
  return s;
}

@pragma('vm:never-inline')
double f64Shorter(Float64List a, Float64List b) {
  var s = 0.0;
  for (var i = 0; i < a.length; i++) {
    if (i == b.length) break;
    s += a[i] * b[i];
  }
  return s;
}

@pragma('vm:never-inline')
void simdScale(Float32x4List a, Float32x4List b) {
  final k = Float32x4.splat(1.5);
  for (var i = 0; i < a.length; i++) {
    a[i] = b[i] * k;
  }
}

@pragma('vm:never-inline')
int byteData(ByteData d) {
  var s = 0;
  for (var i = 0; i < d.lengthInBytes; i += 4) {
    s += d.getInt32(i, Endian.little);
  }
  return s;
}

@pragma('vm:never-inline')
int units(String t) {
  var s = 0;
  for (var i = 0; i < t.length; i++) {
    s += t.codeUnitAt(i);
  }
  return s;
}

/// The body allocates and the list dies with the loop.
@pragma('vm:never-inline')
double allocating(int k) {
  final l = Float64List(n);
  l[k] = 1;
  var s = 0.0;
  for (var i = 0; i < l.length; i++) {
    final v = l[i];
    sink = [v];
    s += v;
  }
  return s;
}

/// The length crosses a collection.
@pragma('vm:never-inline')
int lengths(List<Uint8List> ls) {
  var s = 0;
  for (var i = 0; i < ls.length; i++) {
    final k = ls[i].length;
    sink = [i];
    s += k;
  }
  return s;
}

void main(List<String> args) {
  final rounds = int.parse(args[0]);
  final f = Float64List(n),
      g = Float64List(n),
      h = Float64List(n),
      i32 = Int32List(n),
      u8 = Uint8List(n);
  final li = List<int>.generate(n, (i) => i & 255),
      ld = List<double>.generate(n, (i) => i * 0.5);
  final v1 = Float32x4List(n), v2 = Float32x4List(n);
  for (var i = 0; i < n; i++) {
    f[i] = i * 0.5;
    g[i] = i * 0.25;
    i32[i] = i;
    u8[i] = i;
    v1[i] = Float32x4.splat(i * 0.5);
    v2[i] = Float32x4.splat(1 / (i + 1));
  }
  final view = Float64List.sublistView(f, 1),
      data = ByteData.sublistView(i32),
      text = String.fromCharCodes(u8);
  final v3 = Float32x4List(n - 1), f1 = Float64List(n - 1);
  final small = List.generate(n, (i) => Uint8List(i & 15));
  final all = <String, Object? Function()>{
    'f64Sum': () => f64Sum(f),
    'f64Add': () => f64Add(h, f, g),
    'i32Sum': () => i32Sum(i32),
    'u8Sum': () => u8Sum(u8),
    'u8While': () => u8While(u8),
    'u8Neighbours': () => u8Neighbours(u8),
    'viewSum': () => viewSum(view),
    'coreInt': () => coreInt(li),
    'coreDouble': () => coreDouble(ld),
    'coreWrite': () => coreWrite(li),
    'simdSum': () => simdSum(v1, v2),
    'simdScale': () => simdScale(v1, v2),
    'simdShorter': () => simdShorter(v1, v3),
    'f64Shorter': () => f64Shorter(f, f1),
    'byteData': () => byteData(data),
    'units': () => units(text),
    'allocating': () => allocating(3),
    'lengths': () => lengths(small),
  };
  all.forEach((name, run) {
    var best = 1 << 62;
    for (var r = 0; r < rounds; r++) {
      final w = Stopwatch()..start();
      for (var k = 0; k < 40; k++) {
        sink = run();
      }
      final t = w.elapsedTicks;
      if (t < best) best = t;
    }
    print(
        '$name ${(best * 1e9 / Stopwatch().frequency / 40 / n).toStringAsFixed(4)}');
  });
}
