// The accessors of `ByteData` with the byte order written in the call: the
// values, the bounds, the unmodifiable views and the errors.
import 'dart:typed_data';
import 'dart:typed_data' as typed;

Object? sink;

/// The value or the text of the error.
Object? attempt(Object? Function() run) {
  try {
    return run();
  } catch (e) {
    return '${e.runtimeType}: $e';
  }
}

List<Object?> reads(ByteData d, int at) => [
      attempt(() => d.getInt8(at)),
      attempt(() => d.getUint8(at)),
      attempt(() => d.getInt16(at)),
      attempt(() => d.getInt16(at, Endian.little)),
      attempt(() => d.getUint16(at, Endian.big)),
      attempt(() => d.getUint16(at, Endian.host)),
      attempt(() => d.getInt32(at)),
      attempt(() => d.getInt32(at, typed.Endian.little)),
      attempt(() => d.getUint32(at, Endian.big)),
      attempt(() => d.getUint32(at, Endian.little)),
      attempt(() => d.getInt64(at)),
      attempt(() => d.getInt64(at, Endian.little)),
      attempt(() => d.getUint64(at, Endian.big)),
      attempt(() => d.getUint64(at, Endian.little)),
      attempt(() => d.getFloat32(at)),
      attempt(() => d.getFloat32(at, Endian.little)),
      attempt(() => d.getFloat64(at, Endian.big)),
      attempt(() => d.getFloat64(at, Endian.little)),
    ];

/// The same reads through the dispatch.
List<Object?> dispatched(dynamic d, int at) => [
      attempt(() => d.getInt8(at)),
      attempt(() => d.getUint8(at)),
      attempt(() => d.getInt16(at)),
      attempt(() => d.getInt16(at, Endian.little)),
      attempt(() => d.getUint16(at, Endian.big)),
      attempt(() => d.getUint16(at, Endian.host)),
      attempt(() => d.getInt32(at)),
      attempt(() => d.getInt32(at, Endian.little)),
      attempt(() => d.getUint32(at, Endian.big)),
      attempt(() => d.getUint32(at, Endian.little)),
      attempt(() => d.getInt64(at)),
      attempt(() => d.getInt64(at, Endian.little)),
      attempt(() => d.getUint64(at, Endian.big)),
      attempt(() => d.getUint64(at, Endian.little)),
      attempt(() => d.getFloat32(at)),
      attempt(() => d.getFloat32(at, Endian.little)),
      attempt(() => d.getFloat64(at, Endian.big)),
      attempt(() => d.getFloat64(at, Endian.little)),
    ];

/// One write of each kind, and the bytes after it.
List<Object?> writes(ByteData Function() make, int at, int n, double x) {
  Object? write(void Function(ByteData) run) {
    final d = make();
    final error = attempt(() {
      run(d);
      return null;
    });
    return error ?? d.buffer.asUint8List().join(' ');
  }

  return [
    write((d) => d.setInt8(at, n)),
    write((d) => d.setUint8(at, n)),
    write((d) => d.setInt16(at, n)),
    write((d) => d.setUint16(at, n, Endian.little)),
    write((d) => d.setInt32(at, n, Endian.big)),
    write((d) => d.setUint32(at, n, Endian.host)),
    write((d) => d.setInt64(at, n)),
    write((d) => d.setUint64(at, n, Endian.little)),
    write((d) => d.setFloat32(at, x)),
    write((d) => d.setFloat32(at, x, Endian.little)),
    write((d) => d.setFloat64(at, x, Endian.big)),
    write((d) => d.setFloat64(at, x, Endian.little)),
  ];
}

/// The bits of a NaN after a trip through `double`: 32 and 64 bits, signalling
/// and quiet, in both orders.
void payloads() {
  final d = ByteData(8), to = ByteData(8);
  for (final bits in [0x7f800001, 0xffa12345, 0x7fc54321, 0xffffffff]) {
    d.setUint32(0, bits);
    d.setUint32(4, bits, Endian.little);
    to.setFloat32(0, d.getFloat32(0));
    to.setFloat32(4, d.getFloat32(4, Endian.little), Endian.little);
    print([to.getUint32(0), to.getUint32(4, Endian.little)]);
    to.setFloat64(0, d.getFloat32(0));
    print(to.getUint64(0).toRadixString(16));
  }
  for (final bits in [
    0x7ff0000000000001,
    0x7ff8123456789abc,
    -0x000edcba98765433,
  ]) {
    d.setInt64(0, bits);
    to.setFloat64(0, d.getFloat64(0), Endian.little);
    print(to.getInt64(0, Endian.little).toRadixString(16));
    to.setFloat32(0, d.getFloat64(0));
    print(to.getUint32(0));
  }
}

int order = 0;
T step<T>(String name, T value) {
  print('${order++} $name');
  return value;
}

/// An order that the call does not say.
int chosen(ByteData d, Endian e) => d.getInt32(0, e);

/// The view dies in each turn, right after the read.
int dying(int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    final v =
        ByteData.sublistView(Uint8List(40 + i)..fillRange(0, 40 + i, i), 3)
            .getInt32(1, Endian.little);
    sink = [i, sink == null];
    s += v;
  }
  return s;
}

int sum(ByteData d) {
  var s = 0;
  for (var i = 0; i < d.lengthInBytes; i += 4) {
    s += d.getInt32(i, Endian.little);
  }
  return s;
}

ByteData? maybe(bool some) => some ? ByteData(4) : null;

void main() {
  final bytes = Uint8List.fromList([
    for (var i = 0; i < 24; i++) (i * 73 + 129) & 255,
  ]);
  bytes.setRange(12, 16, [0x7f, 0xc0, 0, 1]);
  final views = [
    ByteData.sublistView(bytes),
    ByteData.view(bytes.buffer, 5, 11),
    ByteData.sublistView(ByteData.view(bytes.buffer, 3), 2, 9),
    ByteData.view(bytes.buffer, 2, 9).asUnmodifiableView(),
    ByteData(0),
    ByteData(3),
  ];
  for (final d in views) {
    print('${d.lengthInBytes} ${d.offsetInBytes}');
    for (var at = -1; at <= d.lengthInBytes + 1; at++) {
      final a = reads(d, at), b = dispatched(d, at);
      if (a.toString() != b.toString()) print('differ at $at: $a $b');
      print(a);
    }
    for (final at in [-9223372036854775808, 9223372036854775807]) {
      print(reads(d, at).toSet());
    }
  }
  for (final (n, x) in [
    (-2, 1.5),
    (0x123456789abcdef, -0.0),
    (-9223372036854775808, double.nan),
    (255, 1e300),
  ]) {
    for (final at in [-1, 0, 1, 4, 5, 9, 10, 12]) {
      print(writes(() => ByteData(12), at, n, x));
    }
    print(writes(() => ByteData.view(Uint8List(14).buffer, 1, 12), 3, n, x));
    print(
      writes(() => ByteData(12).asUnmodifiableView(), 0, n, x).toSet(),
    );
    print(
      writes(() => ByteData(12).asUnmodifiableView(), 99, n, x).toSet(),
    );
  }

  final d = ByteData(16);
  step('view', d).setInt32(step('offset', 4), step('value', 7));
  print(step('view', d).getInt32(step('offset', 4)));
  print([chosen(d..setUint8(0, 1), Endian.little), chosen(d, Endian.big)]);
  d.setFloat64(8, 3);
  print([d.getFloat64(8), maybe(true)?.getInt32(0), maybe(false)?.getInt32(0)]);
  print([
    Float32List(3).lengthInBytes,
    Int64List.sublistView(Int64List(5), 2).lengthInBytes,
    Uint8List(7).lengthInBytes,
    Float64x2List(2).lengthInBytes,
    ByteData.sublistView(Uint16List(6), 1).lengthInBytes,
  ]);
  print([dying(300), sum(ByteData.sublistView(bytes))]);
  print(attempt(() => sum(ByteData(6))));
  payloads();
}
