// sdk-3.14: erro-de-compilacao
// A `static final` field of an extension without a value is null; Dart 3.14
// refuses it, whatever the language version, and the analyzer always did.
extension OnInt on int {
  static final Object? nothing;
}

void main() {
  print(OnInt.nothing);
}
