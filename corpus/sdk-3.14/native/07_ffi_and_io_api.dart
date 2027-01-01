// What `dart:ffi` and `dart:io` gained after 3.6, without a library to load.
import 'dart:ffi';
import 'dart:io';

final class Inner extends Struct {
  @Int32()
  external int a;
  @Int32()
  external int b;
}

final class Pair extends Union {
  @Uint16()
  external int word;
  @Array(2)
  external Array<Uint8> bytes;
}

final class Everything extends Struct {
  @Array(3)
  external Array<Int8> i8;
  @Array(3)
  external Array<Int16> i16;
  @Array(3)
  external Array<Int32> i32;
  @Array(3)
  external Array<Int64> i64;
  @Array(3)
  external Array<Uint8> u8;
  @Array(3)
  external Array<Uint16> u16;
  @Array(3)
  external Array<Uint32> u32;
  @Array(3)
  external Array<Uint64> u64;
  @Array(3)
  external Array<Float> f32;
  @Array(3)
  external Array<Double> f64;
  @Array(3)
  external Array<Bool> flags;
  @Array(3)
  external Array<Pointer<Int8>> pointers;
  @Array(3)
  external Array<Inner> structs;
  @Array(3)
  external Array<Pair> unions;
  @Array(2, 3)
  external Array<Array<Int16>> rows;
  @Array(3)
  external Array<Long> longs;
}

final class NoExit extends IOOverrides {
  @override
  Never exit(int code) => throw StateError('exit $code');
}

void main() {
  final all = Struct.create<Everything>();
  final lists = <List<num>>[
    all.i8.elements,
    all.i16.elements,
    all.i32.elements,
    all.i64.elements,
    all.u8.elements,
    all.u16.elements,
    all.u32.elements,
    all.u64.elements,
    all.f32.elements,
    all.f64.elements,
  ];
  for (final list in lists) {
    list[1] = list is List<int> ? 5 : 0.5;
    list[2] = list is List<int> ? 300 : 2.5;
  }
  print(lists);
  print([all.i8[2], all.u16[2], all.f32[1], all.u64.elements.length]);

  all.flags[2] = true;
  final flags = all.flags.elements;
  flags[0] = true;
  print([flags, all.flags[0], flags.length]);
  final pointers = all.pointers.elements;
  pointers[1] = Pointer.fromAddress(64);
  print([for (final p in pointers) p.address]);
  print([Abi.current(), sizeOf<IntPtr>(), sizeOf<Pointer>(), sizeOf<Long>()]);
  final structs = all.structs.elements;
  structs[1].b = 7;
  try {
    structs[2] = structs[1];
  } on UnsupportedError {
    print('read only');
  }
  print([for (final s in structs) s.a + s.b]);
  final unions = all.unions.elements;
  unions[2].bytes[0] = 1;
  print([for (final u in unions) u.word]);
  final rows = all.rows.elements;
  rows[1][2] = -9;
  print([for (final row in rows) row.elements]);
  final longs = all.longs.elements;
  longs.fillRange(0, 2, 11);
  print([longs, all.longs[1]]);
  try {
    longs[3] = 1;
  } on RangeError {
    print('range');
  }

  IOOverrides.runWithIOOverrides(() {
    try {
      exit(3);
    } on StateError catch (e) {
      print(e.message);
    }
  }, NoExit());
  try {
    IOOverrides.runZoned(
      () => exit(4),
      exit: (code) => throw StateError('zone $code'),
    );
  } on StateError catch (e) {
    print(e.message);
  }
}
