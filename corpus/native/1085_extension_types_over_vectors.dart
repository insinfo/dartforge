import 'dart:typed_data';

// A member that an extension type over a vector or a list of vectors declares
// is the one that runs; the others are those of the representation.
extension type Twice(Float32x4List list) implements List<Float32x4> {
  Float32x4 operator [](int i) => list[i] + list[i];
}

extension type Plus(Float64x2List list) implements List<Float64x2> {
  Float64x2 operator [](int i) => list[i] + Float64x2.splat(100.0);
}

extension type Cut(Float32x4List list) implements List<Float32x4> {
  int get length => 1;
}

extension type Lanes(Int32x4 v) {
  int get x => 100;
  int get y => v.x;
  int get z => v.y;
  int get w => v.z;
}

extension type Floats(Float32x4 v) {
  double get x => 50.0;
  double get y => v.x;
  double get z => v.y;
  double get w => v.z;
  Float32x4 operator +(Float32x4 o) => v - o;
  Float32x4 sqrt() => v;
}

extension type Steps(Float32x4 v) {
  Steps operator +(Float32x4 o) => Steps(v - o);
  Steps operator *(double by) => Steps(v.scale(by));
  Steps operator /(Steps o) => throw 'divided';
}

// Each lane says that it was read, and the third one throws.
extension type Loud(Int32x4 v) {
  int get x => read('x', v.x);
  int get y => read('y', v.y);
  int get z => throw 'z';
  int get w => read('w', v.w);
}

int read(String lane, int v) {
  print(lane);
  return v;
}

// Chosen by name over the operator of the list.
extension Same on Float32x4List {
  Float32x4 operator [](int i) => Float32x4.splat(42.0);
}

extension type Mask(List<int> masks) {
  int get xxxx => masks[0];
  int get xyzw => throw 'mask';
}

void masks(Float32x4 v, Mask Int32x4) {
  final a = v.shuffle(Int32x4.xxxx);
  print(text(a));
  try {
    final b = v.shuffle(Int32x4.xyzw);
    print(text(b));
  } catch (e) {
    print(e);
  }
  final c = v.shuffle(Float32x4.wzyx);
  final d = v.shuffleMix(c, Float32x4.xxyy);
  print('${text(c)} ${text(d)}');
}

void compound() {
  var s = Steps(Float32x4.splat(10.0));
  s += Float32x4.splat(3.0);
  print(text(s.v));
  s *= 2.0;
  print(text(s.v));
  try {
    s /= s;
  } catch (e) {
    print('$e ${text(s.v)}');
  }
  var p = Float32x4.splat(1.0);
  p += Float32x4.splat(2.0);
  p *= p;
  print(text(p));
}

String text(Float32x4 v) => '${v.x} ${v.y} ${v.z} ${v.w}';
String bits(Int32x4 v) => '${v.x} ${v.y} ${v.z} ${v.w}';

Float32x4 sum(List<Float32x4> l) {
  var s = Float32x4.zero();
  for (var i = 0; i < l.length; i++) {
    s += l[i];
  }
  return s;
}

void main() {
  final l = Float32x4List(3);
  for (var i = 0; i < l.length; i++) {
    l[i] = Float32x4(i + 1.0, i + 2.0, i + 3.0, i + 4.0);
  }
  // The operator of the extension type, in a sum, as an operand and alone.
  final t = Twice(l);
  var s = Float32x4.zero();
  for (var i = 0; i < t.length; i++) {
    s += t[i];
  }
  print(text(s));
  print(text(t[1] * t[1]));
  final one = t[2];
  print(text(one));
  // As a `List<Float32x4>`, the operator of the list.
  print(text(sum(t)));

  final p = Plus(Float64x2List(2));
  final q = p[0] + p[1];
  print('${q.x} ${q.y} ${p.first.x}');

  final c = Cut(l);
  var u = Float32x4.zero();
  for (var i = 0; i < c.length; i++) {
    u += c[i];
  }
  print(text(u));

  // The lanes of the conversions between the two vectors.
  final v = Lanes(Int32x4(1, 2, 3, 4));
  final f = Float32x4(v.x.toDouble(), v.y.toDouble(), v.z.toDouble(), v.w.toDouble());
  print(text(f));
  final w = v.v;
  final g = Float32x4(w.x.toDouble(), w.y.toDouble(), w.z.toDouble(), w.w.toDouble());
  print(text(g));
  final r = Floats(Float32x4(1.5, 2.5, 3.5, 4.5));
  final i = Int32x4(r.x.toInt(), r.y.toInt(), r.z.toInt(), r.w.toInt());
  print(bits(i));
  final h = Int32x4(r.x.toInt() >> 1, r.y.toInt() >> 1, r.z.toInt() >> 1, r.w.toInt() >> 1);
  print(bits(h));
  final a = r + Float32x4.splat(1.0);
  print('${text(a)} ${text(r.sqrt())} ${r.x} ${r.y}');

  compound();
  masks(Float32x4(1.0, 2.0, 3.0, 4.0), Mask([0xFF]));
  final n = Same(l)[0];
  print(text(n));
  final loud = Loud(Int32x4(1, 2, 3, 4));
  try {
    final o = Float32x4(loud.x.toDouble(), loud.y.toDouble(), loud.z.toDouble(), loud.w.toDouble());
    print(text(o));
  } catch (e) {
    print(e);
  }
}
