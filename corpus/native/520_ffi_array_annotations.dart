// The layout annotations of `dart:ffi` count by their value, however they are
// written: behind a prefix or an alias, as a constant, with any constant
// expression. A variable first dimension does not count for the size and is not
// checked; `@Packed` has no effect on a union.
import 'dart:ffi' as c;
import 'dart:ffi';
import 'dart:typed_data';

import '520_ffi_array_annotations.dart' as self;

const four = 4;

abstract final class Sizes {
  static const rows = 1 << 1;
  static const columns = -(-rows) + 7 % four - 6 ~/ 2 | 0x1;
}

final class Fixed extends Struct {
  @c.Array(four)
  external c.Array<c.Uint8> bytes;
  @Array(self.four, Sizes.rows)
  external Array<Array<Int16>> grid;
  @c.Array.multi([Sizes.rows, self.Sizes.columns])
  external Array<Array<Int32>> multi;
}

final class Flexible extends Struct {
  @Uint32()
  external int length;
  @Array.variable()
  external Array<Uint16> items;
}

final class FlexibleRows extends Struct {
  @Uint8()
  external int length;
  @c.Array.variable(3)
  external Array<Array<Uint8>> rows;
}

final class FlexibleCubes extends Struct {
  @Uint8()
  external int length;
  @Array.variableMulti([Sizes.rows, 2])
  external Array<Array<Array<Uint8>>> cubes;
}

@Packed(four ~/ 2)
final class Tight extends Struct {
  @Uint8()
  external int a;
  @Uint32()
  external int b;
}

const wide = bool.fromEnvironment('wide', defaultValue: true);
const text = 'abc';
const three = Array<Uint8>(3);
const dimensions = [2, 3];
const packed = Packed(1);
typedef DWORD = Uint32;
typedef Bytes = Array<Uint8>;

abstract final class Annotations {
  static const word = Uint16();
  static const pairs = Array<Uint8>.multi([2, 2]);
}

extension Five on int {
  static const five = 5;
}

enum Kind {
  a,
  b;

  static const count = 2;
}

final class Forms extends Struct {
  @Array(wide ? 4 : 8)
  external Array<Uint8> conditional;
  @Array(int.fromEnvironment('unset', defaultValue: 6))
  external Array<Uint8> environment;
  @Array(text.length)
  external Array<Uint8> length;
  @Array('ab${1}'.length + Five.five)
  external Array<Uint8> sum;
  @three
  external Array<Uint8> variable;
  @Annotations.pairs
  external Array<Array<Uint8>> field;
  @Annotations.word
  external int word;
  @DWORD()
  external int alias;
  @Bytes(2)
  external Array<Uint8> bytes;
  @Array(Kind.count)
  external Array<Uint8> ofEnum;
  @Array.multi(wide ? [1, 2] : [3, 4])
  external Array<Array<Uint8>> list;
  @c.Array<c.Uint8>.multi([if (wide) 2, ...dimensions])
  external Array<Array<Array<Uint8>>> elements;
}

@Packed(wide ? 2 : 4)
final class Tight2 extends Struct {
  @Uint8()
  external int a;
  @Uint32()
  external int b;
}

@packed
final class Tight1 extends Struct {
  @Uint8()
  external int a;
  @Uint32()
  external int b;
}

@Packed(1)
final class Either extends Union {
  @Uint8()
  external int a;
  @Uint32()
  external int b;
}

final class AfterByte extends Struct {
  @Uint8()
  external int a;
  external Either b;
}

String attempt(Object? Function() f) {
  try {
    return '${f()}';
  } on RangeError catch (e) {
    return '$e';
  }
}

void main() {
  print([
    Sizes.columns,
    sizeOf<Fixed>(),
    sizeOf<Flexible>(),
    sizeOf<FlexibleRows>(),
    sizeOf<FlexibleCubes>(),
    sizeOf<Tight>(),
    sizeOf<Forms>(),
    sizeOf<Tight2>(),
    sizeOf<Tight1>(),
    sizeOf<AfterByte>(),
  ]);
  final bytes = Uint8List(256);

  final fixed = Struct.create<Fixed>(bytes);
  fixed.bytes[3] = 300;
  fixed.grid[3][1] = -5;
  fixed.multi[1][Sizes.columns - 1] = 77;
  print([fixed.bytes[3], fixed.grid[3][1], fixed.multi[1][Sizes.columns - 1]]);
  print(attempt(() => fixed.bytes[4]));
  print(attempt(() => fixed.grid[1][2]));
  print(attempt(() => fixed.multi[Sizes.rows]));

  final flexible = Struct.create<Flexible>(bytes);
  flexible.length = 20;
  for (var i = 0; i < flexible.length; i++) {
    flexible.items[i] = i * i;
  }
  print([for (var i = 0; i < flexible.length; i++) flexible.items[i]]);
  print(bytes.buffer.asUint16List()[2 + 19]);

  Struct.create<FlexibleRows>(bytes).rows[9][2] = 11;
  print(bytes[1 + 9 * 3 + 2]);
  Struct.create<FlexibleCubes>(bytes).cubes[5][1][1] = 12;
  print(bytes[1 + 5 * 4 + 3]);

  final forms = Struct.create<Forms>(Uint8List(sizeOf<Forms>()));
  forms.alias = 0x01020304;
  forms.word = 0xffff + 6;
  forms.elements[1][1][2] = 9;
  forms.list[0][1] = 8;
  print([forms.alias, forms.word, forms.elements[1][1][2], forms.list[0][1]]);
  print(attempt(() => forms.conditional[4]));
  print(attempt(() => forms.environment[6]));
  print(attempt(() => forms.length[3]));
  print(attempt(() => forms.sum[8]));
  print(attempt(() => forms.variable[3]));
  print(attempt(() => forms.field[1][2]));
  print(attempt(() => forms.bytes[2]));
  print(attempt(() => forms.elements[1][1][3]));
}
