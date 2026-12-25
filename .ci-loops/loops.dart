import 'dart:typed_data';

@pragma('vm:never-inline')
int sum(int n, int x) {
  for (var i = 0; i < n; i++) {
    x = x * 31 + i;
  }
  return x;
}

@pragma('vm:never-inline')
void axpy(Float64List y, Float64List x, double k, int n) {
  for (var i = 0; i < n; i++) {
    y[i] = y[i] + k * x[i];
  }
}

@pragma('vm:never-inline')
int bytes(Uint8List b) {
  var s = 0;
  for (var i = 0; i < b.length; i++) {
    s += b[i];
  }
  return s;
}

@pragma('vm:never-inline')
int list(List<int> l) {
  var s = 0;
  for (var i = 0; i < l.length; i++) {
    s += l[i];
  }
  return s;
}

@pragma('vm:never-inline')
void product(Float64List a, Float64List b, Float64List c, int n) {
  for (var i = 0; i < n; i++) {
    for (var j = 0; j < n; j++) {
      var s = 0.0;
      for (var k = 0; k < n; k++) {
        s += a[i * n + k] * b[k * n + j];
      }
      c[i * n + j] = s;
    }
  }
}

@pragma('vm:never-inline')
int next(int x) => x.isEven ? x ~/ 2 : 3 * x + 1;

@pragma('vm:never-inline')
int calls(int n, int x) {
  for (var i = 0; i < n; i++) {
    x = next(x) + 1;
  }
  return x;
}

@pragma('vm:never-inline')
int units(String s) {
  var h = 0;
  for (var i = 0; i < s.length; i++) {
    h = (h * 31 + s.codeUnitAt(i)) & 0xffffff;
  }
  return h;
}

void main(List<String> args) {
  final n = int.parse(args[1]), size = int.parse(args[2]);
  final x = Float64List(size), y = Float64List(size), b = Uint8List(size);
  final l = List<int>.generate(size, (i) => i), s = 'ab' * size;
  final z = Float64List(size * size > 1 << 20 ? 1 : size * size);
  final a = Float64List(z.length)..fillRange(0, z.length, 0.5);
  for (var i = 0; i < size; i++) {
    x[i] = i * 0.5;
    b[i] = i;
  }
  var r = 1;
  for (var t = 0; t < n; t++) {
    switch (args[0]) {
      case 'sum':
        r = sum(size, r);
      case 'axpy':
        axpy(y, x, 1.0 / (t + 1), size);
      case 'bytes':
        r += bytes(b);
      case 'list':
        r += list(l);
      case 'product':
        product(a, a, z, size);
      case 'calls':
        r = calls(size, r);
      case 'units':
        r += units(s);
    }
  }
  print([r, y[size - 1], z[0]]);
}
