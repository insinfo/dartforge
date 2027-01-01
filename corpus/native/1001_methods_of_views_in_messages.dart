// A typed list, a view or a SIMD value of a message has its methods in an isolate
// that never made one of its class.
import 'dart:ffi';
import 'dart:isolate';
import 'dart:typed_data';

String read(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return '$e'.split('\n').first;
  }
}

Future<void> main() async {
  final makes = <String, Object Function()>{
    'unmodifiable': () => Uint8List.fromList([1, 2]).asUnmodifiableView(),
    'sublist': () => Uint8List.sublistView(Uint8List.fromList([1, 2]), 1),
    'bytes': () => Uint8List.fromList([1, 2]),
    'data': () => ByteData(3),
    'unmodifiable data': () => ByteData(3).asUnmodifiableView(),
    'data view': () => ByteData.sublistView(Uint8List(4), 1),
    'doubles': () => Float64List(2).asUnmodifiableView(),
    'float list': () => Float32List(2),
    'clamped': () => Uint8ClampedList(2),
    'shorts': () => Int16List.sublistView(Int16List(3), 1),
    'buffer': () => Uint8List(2).buffer,
    'simd': () => Float64x2List(2),
    'simd view': () => Int32x4List.sublistView(Int32x4List(2), 1),
    'simd value': () => Float64x2(1, 2),
    'pointer': () => Pointer<Int32>.fromAddress(16),
    'big': () => 1 << 62,
    'record': () => (1, 2.5),
    'bigint': () => BigInt.one << 80,
  };
  for (final e in makes.entries) {
    final v = e.value();
    final port = ReceivePort();
    port.sendPort.send(v);
    final all = [
      await Isolate.run(() => read(() => v.runtimeType == v.runtimeType)),
      await Isolate.run(() => read(() => e.key.startsWith('simd') ? '' : v.toString())),
      await Isolate.run(() => read(() => v.hashCode == v.hashCode && v == v)),
      await Isolate.run(() => read(() => v is List<int>)),
      await Isolate.run(() => read(() => (v as dynamic).lengthInBytes)).then((t) => t.length < 4 ? t : 'none'),
    ];
    print('${e.key}: $all ${read(() => v.runtimeType) == read(() => '${v.runtimeType}')} ${await port.first is Object}');
  }
}
