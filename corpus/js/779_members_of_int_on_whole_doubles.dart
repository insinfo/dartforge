// diverge-ddc: on the web every whole number is an `int`, the infinities included.
String attempt(Object? Function() body) {
  try {
    return '${body()}';
  } on NoSuchMethodError {
    return 'NoSuchMethodError';
  } on Error {
    return 'error';
  }
}

void main() {
  for (final dynamic d in [2.0, -0.0, 1e300, -1e21, double.infinity, double.negativeInfinity]) {
    print([
      attempt(() => d.isEven),
      attempt(() => d.isOdd),
      attempt(() => d.bitLength),
      attempt(() => d.toSigned(4)),
      attempt(() => d.toUnsigned(4)),
      attempt(() => d.gcd(6)),
      attempt(() => d.isEven = true),
    ]);
  }
  final dynamic half = 6.5;
  print([
    attempt(() => half | 1),
    attempt(() => half & 3),
    attempt(() => half ^ 1),
    attempt(() => half << 1),
    attempt(() => half >> 1),
    attempt(() => half >>> 1),
    attempt(() => half ~/ 2),
    attempt(() => half.toRadixString(10)),
  ]);
}
