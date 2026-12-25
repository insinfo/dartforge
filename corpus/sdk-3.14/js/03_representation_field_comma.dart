// The representation field of an extension type may end in a comma (Dart 3.13).
// dart format off
extension type const Meters(int value,) {
  Meters operator +(Meters other) => Meters(value + other.value);
}

extension type Box<T>(
  T content,
) {}
// dart format on

void main() {
  const a = Meters(3);
  print((a + const Meters(4)).value);
  print(Box<String>('x').content);
}
