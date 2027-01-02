import 'dart:ffi';

extension Types on int {
  static const word = Int16();
  static const pair = Array<Int8>(2);
  static const packed = Packed(1);
}
