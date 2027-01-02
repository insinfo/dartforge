import 'dart:typed_data';

@pragma('vm:never-inline')
int asWritten(ByteData d) {
  var s = 0;
  for (var i = 0; i < d.lengthInBytes; i += 4) s += d.getInt32(i, Endian.little);
  return s;
}

@pragma('vm:never-inline')
int inLocals(ByteData d) {
  var s = 0;
  final n = d.lengthInBytes;
  const e = Endian.little;
  for (var i = 0; i < n; i += 4) s += d.getInt32(i, e);
  return s;
}

@pragma('vm:never-inline')
int big(ByteData d) {
  var s = 0;
  for (var i = 0; i < d.lengthInBytes; i += 4) s += d.getInt32(i);
  return s;
}

@pragma('vm:never-inline')
int oneByte(ByteData d) {
  var s = 0;
  for (var i = 0; i < d.lengthInBytes; i += 4) s += d.getUint8(i);
  return s;
}

@pragma('vm:never-inline')
int view(ByteData d) {
  final l = Int32List.sublistView(d);
  var s = 0;
  for (var i = 0; i < l.length; i++) s += l[i];
  return s;
}

@pragma('vm:never-inline')
void writes(ByteData d) {
  for (var i = 0; i < d.lengthInBytes; i += 4) d.setInt32(i, i, Endian.little);
}

@pragma('vm:never-inline')
double doubles(ByteData d) {
  var s = 0.0;
  for (var i = 0; i < d.lengthInBytes; i += 8) s += d.getFloat64(i, Endian.little);
  return s;
}

void main() {
  final b = ByteData(4000);
  num r = 0;
  void time(String name, int per, num Function() body) {
    var best = 1 << 60;
    for (var k = 0; k < 20; k++) {
      final w = Stopwatch()..start();
      for (var i = 0; i < 1000; i++) r += body();
      if (w.elapsedMicroseconds < best) best = w.elapsedMicroseconds;
    }
    print('$name ${(best / per).toStringAsFixed(2)} ns');
  }

  time('setInt32 little', 1000, () {
    writes(b);
    return 1;
  });
  time('getInt32 little', 1000, () => asWritten(b));
  time('getInt32 little, length and order in locals', 1000, () => inLocals(b));
  time('getInt32 big', 1000, () => big(b));
  time('getUint8', 1000, () => oneByte(b));
  time('view Int32List', 1000, () => view(b));
  b.setFloat64(0, 0);
  for (var i = 0; i < 4000; i += 8) b.setFloat64(i, i / 3, Endian.little);
  time('getFloat64 little', 500, () => doubles(b));
  print(r);
}
