import 'dart:typed_data';

/// The position of [needle] in [text], four lanes at a time.
int search(Int32List text, int needle) {
  final lanes = Int32x4List.view(text.buffer, 0, text.length ~/ 4);
  final wanted = Int32x4(needle, needle, needle, needle);
  for (var i = 0; i < lanes.length; i++) {
    final mask = lanes[i].equal(wanted).signMask;
    if (mask != 0) return i * 4 + (mask & -mask).bitLength - 1;
  }
  for (var i = lanes.length * 4; i < text.length; i++) {
    if (text[i] == needle) return i;
  }
  return -1;
}

void main() {
  final a = Int32x4(1, -2, 3, 0x7fffffff), b = Int32x4(1, 2, -3, -1);
  for (final r in [
    a.equal(b),
    a.notEqual(b),
    a.lessThan(b),
    a.lessThanOrEqual(b),
    a.greaterThan(b),
    a.greaterThanOrEqual(b),
    a.min(b),
    a.max(b),
  ]) {
    print([r.x, r.y, r.z, r.w]);
  }
  for (final r in [
    Int32x4.splat(-7),
    Int32x4.zero(),
    ~a,
    a.andNot(b),
    -a,
    -Int32x4.splat(-0x80000000),
    a.abs(),
    b.abs(),
    Int32x4.splat(-0x80000000).abs(),
    a << 1,
    a << 31,
    a >> 1,
    b >> 31,
    b >>> 28,
    a >>> 0,
  ]) {
    print([r.x, r.y, r.z, r.w]);
  }
  for (final shift in [32, 33, 64, -1]) {
    for (final f in [() => b << shift, () => b >> shift, () => b >>> shift]) {
      try {
        final r = f();
        print([shift, r.x, r.y, r.z, r.w]);
      } catch (e) {
        print([shift, e is ArgumentError]);
      }
    }
  }
  for (final m in [a, a.equal(a), Int32x4.zero(), a.equal(b)]) {
    print([m.anyTrue, m.allTrue]);
  }
  final text = Int32List.fromList([for (var i = 0; i < 103; i++) i * i - 50]);
  print([
    for (final n in [-50, -49, 50, 10151, 10354, 7]) search(text, n),
  ]);
}
