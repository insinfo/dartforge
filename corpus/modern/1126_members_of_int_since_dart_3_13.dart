// requer-dart: 3.13
// ddc-wrong: dartdevc has one prototype for `int` and `double`, so 2.5.oneBitCount answers; the VM and dart2js throw NoSuchMethodError.
// The members that `int` has since Dart 3.13 do not exist on a dynamic double that is not an integer.
String attempt(Object? Function() body) {
  try {
    return '${body()}';
  } on NoSuchMethodError {
    return 'NoSuchMethodError';
  }
}

void main() {
  for (final dynamic d in [12, 1, 255, 2.5, -0.5, double.nan]) {
    print([attempt(() => d.oneBitCount), attempt(() => d.trailingZeroBitCount)]);
  }
}
