// An import prefix hides an imported name, with the import of the name before or after it.
import 'dart:math' as text;
import 'dart:convert' as Shape;
import 'dart:core' as sum;
import 'lib.dart';
import 'dart:core';
import 'lib.dart' as lib;
import 'dart:math' as max show min;

const Shape.JsonCodec codec = Shape.JsonCodec();
@Deprecated("x")
void main() {
  print(text.max(1, 2));
  text.Point<int> p = text.Point(1, 2);
  print(p);
  print(codec.encode([1, Shape.json.decode('2')]));
  print(sum.int.parse('3'));
  print(max.min(4, 5));
  print(lib.text());
  print(lib.Shape() is lib.Shape);
  lib.sum = 6;
}
