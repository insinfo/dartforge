// `@Array` with a variable first dimension that counts for the size (Dart 3.7)
// and the list views of an array (`elements`).
import 'dart:ffi';
import 'dart:typed_data';

final class Name extends Struct {
  @Uint32()
  external int length;
  @Array.variableWithVariableDimension(1)
  external Array<Uint16> units;
}

final class Rows extends Struct {
  @Uint8()
  external int count;
  @Array.variableWithVariableDimension(2, 3)
  external Array<Array<Uint8>> rows;
}

final class Cubes extends Struct {
  @Uint8()
  external int count;
  @Array.variableMulti([2, 2], variableDimension: 1)
  external Array<Array<Array<Uint8>>> cubes;
}

final class Fixed extends Struct {
  @Array(4)
  external Array<Int32> numbers;
  @Array(2, 3)
  external Array<Array<Double>> grid;
}

void main() {
  print([sizeOf<Name>(), sizeOf<Rows>(), sizeOf<Cubes>(), sizeOf<Fixed>()]);
  final bytes = Uint8List(256);
  final name = Struct.create<Name>(bytes);
  const text = 'variable';
  name.length = text.length;
  for (var i = 0; i < text.length; i++) {
    name.units[i] = text.codeUnitAt(i);
  }
  print(
    String.fromCharCodes([for (var i = 0; i < name.length; i++) name.units[i]]),
  );
  Struct.create<Rows>(bytes).rows[9][2] = 11;
  print(bytes[1 + 9 * 3 + 2]);
  Struct.create<Cubes>(bytes).cubes[5][1][1] = 12;
  print(bytes[1 + 5 * 4 + 3]);

  final fixed = Struct.create<Fixed>(bytes);
  final Int32List numbers = fixed.numbers.elements;
  numbers.setAll(0, [4, 3, 2, 1]);
  print([fixed.numbers[0], fixed.numbers[3], numbers.length]);
  for (var i = 0; i < 2; i++) {
    for (var j = 0; j < 3; j++) {
      fixed.grid[i][j] = i + j / 4;
    }
  }
  print([for (final row in fixed.grid.elements) row.elements]);
}
