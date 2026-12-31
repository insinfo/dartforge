// The CFE opens the private libraries of the SDK to these two packages, on every
// target.
import 'package:dart_internal/src/first.dart' as p0;
import 'package:dynamic_modules/src/second.dart' as p1;

void main() {
  print(p0.digit(65));
  print(p1.hexDigitValue(66));
}
