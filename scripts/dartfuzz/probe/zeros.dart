// -0.0 outside the keys of sets and maps. Nothing here is a set or a map.
import 'dart:math';
import 'dart:typed_data';

int? neverWritten = -0;
int? written = -0;
double? doubleNeverWritten = -0.0;
num zero() => DateTime.now().year > 0 ? -0.0 : 1;
double dzero() => DateTime.now().year > 0 ? -0.0 : 1;
String s(Object? v) => v is num && v == 0 ? (v.isNegative ? 'minus' : 'plus') : '$v';
void main() {
  written = DateTime.now().year > 0 ? written : 1;
  print('never written $neverWritten ${s(neverWritten)}');
  print('written $written ${s(written)}');
  print('double $doubleNeverWritten ${s(doubleNeverWritten)}');
  var local = -0;
  print('local $local ${s(local)} ${local.toString()}');
  const c = -0;
  print('const $c ${s(c)} ${c.toString()}');
  const cd = -0.0;
  print('const double $cd ${s(cd)} ${cd.toString()}');
  print('min ${s(min(0.0, dzero()))} ${s(min(dzero(), 0.0))} ${s(min(0, zero()))} ${s(min(zero(), 0))}');
  print('max ${s(max(0.0, dzero()))} ${s(max(dzero(), 0.0))} ${s(max(0, zero()))} ${s(max(zero(), 0))}');
  print('min constant ${s(min(0.0, -0.0))} ${s(min(-0.0, 0.0))} max ${s(max(0.0, -0.0))} ${s(max(-0.0, 0.0))}');
  print('identical ${identical(0.0, dzero())} ${identical(dzero(), dzero())} ${identical(-0.0, dzero())}');
  print('equal ${0.0 == dzero()} compare ${0.0.compareTo(dzero())} ${dzero().compareTo(0.0)} ${dzero().compareTo(dzero())}');
  print('text ${dzero()} ${dzero().toString()} ${dzero().toStringAsFixed(1)} ${dzero().toStringAsExponential()} ${dzero().toStringAsPrecision(2)}');
  print('round ${s(dzero().round())} ${s(dzero().roundToDouble())} ${s((-0.2).roundToDouble())} ${s(dzero().toInt())} ${s(dzero().truncate())} ${s(dzero().floor())} ${s(dzero().ceil())} ${s((-0.5).ceil())} ${s((-0.5).ceilToDouble())}');
  print('abs ${s(dzero().abs())} neg ${s(-dzero())} sign ${s(dzero().sign)} clamp ${s(dzero().clamp(0.0, 1.0))} ${s(0.0.clamp(dzero(), 1.0))}');
  print('arithmetic ${s(dzero() + 0.0)} ${s(dzero() + dzero())} ${s(dzero() - 0.0)} ${s(dzero() * 1)} ${s(0 * -1)} ${s(x() * -1)} ${s(x() * 5)} ${s(dzero() % 5)} ${s(-5 % 5)} ${s((-5).remainder(5))} ${s(0 ~/ -5)} ${s(x() ~/ -5)} ${s(-x())}');
  var f64 = Float64List.fromList([-0.0, 0.0]), f32 = Float32List.fromList([-0.0]);
  print('typed ${s(f64[0])} $f64 ${s(f32[0])} $f32 ${ByteData.view(f64.buffer).getUint8(7)} ${(ByteData(8)..setFloat64(0, dzero())).getUint8(0)}');
  print('simd ${Float32x4(-0.0, 0.0, 0, 0).signMask} ${Float64x2(-0.0, 0.0).signMask} ${Float32x4(-0.0, 0.0, 0, 0)} ${Float64x2(-0.0, 0.0).min(Float64x2(0.0, -0.0))} ${Float64x2(-0.0, 0.0).max(Float64x2(0.0, -0.0))}');
  print('list ${[dzero()].contains(0.0)} ${[0.0].indexOf(dzero())} ${[dzero()]} ${[0.0, dzero()].reduce(min)}');
  print('hash ${dzero().hashCode == 0.0.hashCode} ${Object.hash(dzero(), 1) == Object.hash(0.0, 1)}');
  print('record ${(dzero(), 1) == (0.0, 1)} ${(dzero(),)} switch ${switch (dzero()) { 0.0 => 'zero', _ => 'other' }}');
  print('math ${s(sqrt(dzero()))} ${s(sin(dzero()))} ${s(pow(dzero(), 1))} ${s(pow(dzero(), 3))} ${s(atan2(dzero(), 1.0))} ${s(double.parse('-0.0'))} ${s(double.parse('-0'))} ${s(num.parse('-0'))} ${s(int.parse('-0'))}');
}

int x() => DateTime.now().year > 0 ? 0 : 1;
