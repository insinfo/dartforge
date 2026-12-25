// ddc-wrong: dartdevc 3.6.2 has one prototype for `int` and `double`, so 2.5.isEven, 2.5.gcd(6) and the other members of `int` answer on a double; the VM and dart2js throw NoSuchMethodError.
// A member that only `int` has does not exist on a dynamic double that is not
// an integer, whether it is called, read or torn off. The same names in a
// class of the program, and the members every number has, stay.
String attempt(Object? Function() body) {
  try {
    return '${body()}';
  } on NoSuchMethodError {
    return 'NoSuchMethodError';
  }
}

void show(dynamic d) {
  print([
    attempt(() => d.isEven),
    attempt(() => d.isOdd),
    attempt(() => d.bitLength),
    attempt(() => d.toSigned(4)),
    attempt(() => d.toUnsigned(4)),
    attempt(() => d.gcd(6)),
    attempt(() => d.modPow(2, 3)),
    attempt(() => d.modInverse(7)),
    attempt(() => d.gcd is Function),
    attempt(() => Function.apply(d.gcd, [9])),
  ]);
}

class Own {
  bool get isEven => true;
  int get bitLength => 11;
  int gcd(int other) => other + 1;
}

class Forwarding {
  @override
  dynamic noSuchMethod(Invocation i) => '${i.memberName == #isEven} ${i.positionalArguments}';
}

void main() {
  show(3);
  show(2.5);
  show(-0.5);
  show(double.nan);
  dynamic d = 2.5;
  print([d.round().isEven, attempt(() => d.floor().bitLength)]);
  print([d.abs(), d.floor(), d.isNegative, d.clamp(3, 4), d.toStringAsFixed(2)]);
  print([attempt(() => d.isEven = true), attempt(() => d.missing)]);
  dynamic o = Own();
  print([o.isEven, o.bitLength, o.gcd(4), (o.gcd as Function)(5)]);
  dynamic f = Forwarding();
  print([f.isEven, f.gcd(3)]);
}
