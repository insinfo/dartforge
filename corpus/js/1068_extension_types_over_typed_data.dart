// An extension type may implement the classes of dart:typed_data, which a class
// may not: its own members hide theirs, and the others are those of the value.
import 'dart:typed_data';

extension type Bytes(Uint8List list) implements Uint8List {
  int get first => list[0] + 100;
  int operator [](int i) => list[i] * 2;
}

extension type Record(ByteData data) implements ByteData {
  int get lengthInBytes => data.lengthInBytes ~/ 4;
  int getInt32(int i) => -data.getInt32(i * 4, Endian.little);
}

extension type Anything(TypedData data) implements TypedData {}

extension type Named<T extends TypedData>(T data) implements TypedData {
  T get same => data;
}

typedef Words = Uint16List;

extension type Text(Words words) implements Words {}

// The lanes and operators that are not redeclared are those of the vector.
extension type Lanes(Int32x4 vector) implements Int32x4 {
  int get x => 100;
}

extension type Halves(Float32x4 vector) implements Float32x4 {
  double get x => 50.5;
  Float32x4 operator +(Float32x4 other) => vector - other;
  Float32x4 sqrt() => vector;
}

extension type Doubled(Float32x4List list) implements Float32x4List {
  void operator []=(int i, Float32x4 v) => list[i] = v + v;
}

void vectors() {
  final v = Lanes(Int32x4(1, 2, 3, 4));
  final f = Float32x4(v.x.toDouble(), v.y.toDouble(), v.z.toDouble(), v.w.toDouble());
  print('${f.x.toInt()} ${f.y.toInt()} ${f.z.toInt()} ${f.w.toInt()}');
  final r = Halves(Float32x4(1.5, 2.5, 3.5, 4.5));
  final i = Int32x4(r.x.toInt(), r.y.toInt(), r.z.toInt(), r.w.toInt());
  print('${i.x} ${i.y} ${i.z} ${i.w}');
  final s = r + Float32x4.splat(1.0);
  final q = r.sqrt();
  final m = r * r;
  print('${s.x} ${s.y} ${q.x} ${q.y} ${m.x} ${m.y}');
  final l = Doubled(Float32x4List(2));
  for (var k = 0; k < l.length; k++) {
    l[k] = Float32x4.splat(k + 1.0);
    l[k] += Float32x4.splat(0.25);
  }
  print('${l.list[0].x} ${l.list[1].x} ${l[1].y}');
}

// A length of its own, in a loop over the bytes.
extension type Front(Uint8List bytes) implements Uint8List {
  int get length => bytes.length ~/ 2;
}

int front(Front f) {
  var s = 0;
  for (var i = 0; i < f.length; i++) {
    s += f[i];
  }
  return s;
}

int sum(List<int> l) {
  var s = 0;
  for (var i = 0; i < l.length; i++) {
    s += l[i];
  }
  return s;
}

void main() {
  final bytes = Bytes(Uint8List.fromList([1, 2, 3]));
  print('${bytes.first} ${bytes[1]} ${bytes.last} ${bytes.length} ${sum(bytes)}');
  bytes[1] = 257;
  print('${bytes[1]} ${bytes.list[1]} ${bytes is Uint8List} ${bytes.sublist(1)}');
  var s = 0;
  for (var i = 0; i < bytes.length; i++) {
    s += bytes[i];
  }
  for (final b in bytes) {
    s += b;
  }
  print(s);
  final record = Record(ByteData(8)..setInt32(4, 7, Endian.little));
  print('${record.lengthInBytes} ${record.data.lengthInBytes}');
  print('${record.getInt32(1)} ${record.getUint8(4)} ${record.getInt16(4)}');
  print('${Anything(ByteData(3)).lengthInBytes} ${Anything(bytes).elementSizeInBytes}');
  print(Named(Float32List(2)).same.lengthInBytes);
  print('${Text(Uint16List.fromList([65, 66]))} ${String.fromCharCodes(Text(Words(1)))}'.length);
  final f = Front(Uint8List.fromList([1, 2, 3, 4]));
  print('${front(f)} ${sum(f)}');
  vectors();
}
