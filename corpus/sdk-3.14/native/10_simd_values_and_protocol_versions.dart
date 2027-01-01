// What the VM of 3.14 changed without a new name in its libraries: `min` and `max` of
// the SIMD classes follow IEEE 754, their text is `V128`, and the versions of the
// native API and of the service protocol are others.
import 'dart:developer';
import 'dart:ffi';
import 'dart:typed_data';

String lane(double v) => v.isNaN ? 'nan' : '$v';
String f4(Float32x4 v) => [v.x, v.y, v.z, v.w].map(lane).join(' ');
String d2(Float64x2 v) => [v.x, v.y].map(lane).join(' ');
String i4(Int32x4 v) => [v.x, v.y, v.z, v.w].join(' ');

@pragma('vm:never-inline')
T opaque<T>(T v) => v;

/// Boxed operands: the call goes through the class.
@pragma('vm:never-inline')
List<Object?> boxed(dynamic a, dynamic b) => [a.min(b), a.max(b), b.min(a), b.max(a)];

@pragma('vm:never-inline')
(double, double) range(Float32List v) {
  final lanes = Float32x4List.sublistView(v);
  var least = Float32x4.splat(double.infinity), most = -least;
  for (var i = 0; i < lanes.length; i++) {
    least = least.min(lanes[i]);
    most = most.max(lanes[i]);
  }
  final low = least.min(least.shuffle(Float32x4.zwxy));
  final high = most.max(most.shuffle(Float32x4.zwxy));
  return (low.min(low.shuffle(Float32x4.yxwz)).x, high.max(high.shuffle(Float32x4.yxwz)).x);
}

Future<void> main() async {
  final values = [double.nan, -0.0, 0.0, 1.5, -2.5, double.infinity, double.negativeInfinity];
  for (final x in values) {
    for (final y in values) {
      final a = Float32x4(x, y, x, 1), b = Float32x4(y, x, 1, y);
      final c = Float64x2(x, y), d = Float64x2(y, x);
      print('${lane(x)} ${lane(y)}: ${f4(a.min(b))} | ${f4(a.max(b))} | ${d2(c.min(d))} | ${d2(c.max(d))}');
      final r = boxed(opaque(a), opaque(b)).cast<Float32x4>();
      final s = boxed(opaque(c), opaque(d)).cast<Float64x2>();
      print('  ${r.map(f4).join(' | ')} | ${s.map(d2).join(' | ')}');
    }
  }
  print(f4(Float32x4(-5, 0.5, 5, -0.0).clamp(Float32x4.zero(), Float32x4.splat(1))));
  print(range(Float32List.fromList([3, 1, 4, 1.5, -9, 2, 6, 5])));
  print(range(Float32List.fromList([3, 1, 4, double.nan, -9, 2, 6, 5])));

  // The members of `Int32x4`, in one expression and through the class.
  final a = Int32x4(1, -2, 0x7fffffff, -0x80000000), b = Int32x4(3, -5, 1, -1);
  print(i4((-a + ~b).abs().min(b << 2).max(a >> 3)));
  print(i4(a.andNot(b) + Int32x4.splat(opaque(7)) - Int32x4.zero()));
  print([a.lessThan(b).anyTrue, a.equal(a).allTrue, a.notEqual(a).anyTrue]);
  final dynamic untyped = opaque<Object>(a);
  print(i4(untyped.min(b) as Int32x4));
  print(i4((untyped << 33) as Int32x4));

  for (final Object v in [Float32x4.zero(), Int32x4.zero(), Float64x2.zero()]) {
    print('$v ${Error.safeToString(v)} ${[v]}');
  }
  print(Float32x4List(2));
  print(Int32x4List(1).asUnmodifiableView());
  print([NativeApi.majorVersion, NativeApi.minorVersion]);
  final info = await Service.getInfo();
  // An executable is of the product profile, which has no service.
  const product = bool.fromEnvironment('dart.vm.product');
  print([info.majorVersion == (product ? 0 : 4), info.minorVersion == (product ? 0 : 21)]);
}
