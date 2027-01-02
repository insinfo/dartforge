// ddc-wrong: dartdevc 3.6.2 has one prototype for `int` and `double`, so 2.5.isEven, 2.5.gcd(6) and the other members of `int` answer on a double; the VM and dart2js throw NoSuchMethodError.
// prod-follows-vm: dart2js answers `~d` on a captured variable that holds a double (UP99)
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

// A type variable whose bound is `dynamic`, and a pattern.
void bounded<T extends dynamic>(T x) => print([
      attempt(() => x.isEven),
      attempt(() => x.bitLength),
      attempt(() => x.gcd(4)),
      attempt(() => x.gcd is Function),
      attempt(() => ~x & 15),
    ]);

String matched(dynamic d) => attempt(() {
      if (d case num(:final isNegative)) print(isNegative);
      if (d case dynamic(:var isEven)) return isEven;
      return 'no';
    });

class Own {
  bool get isEven => true;
  int get bitLength => 11;
  int gcd(int other) => other + 1;
}

class Forwarding {
  @override
  dynamic noSuchMethod(Invocation i) => '${i.memberName == #isEven} ${i.positionalArguments}';
}

Future<void> main() async {
  show(3);
  show(2.5);
  show(-0.5);
  show(double.nan);
  dynamic d = 2.5;
  print([d.round().isEven, attempt(() => d.floor().bitLength)]);
  print([d.abs(), d.floor(), d.isNegative, d.clamp(3, 4), d.toStringAsFixed(2)]);
  print([attempt(() => d.isEven = true), attempt(() => d.missing)]);
  print([attempt(() => ~d), attempt(() => d?.isEven), attempt(() => d.bitLength += 1)]);
  // The arguments are evaluated before the call fails.
  var calls = 0;
  int next() => ++calls;
  print([attempt(() => d.gcd(next())), attempt(() => d..gcd(next())), calls]);
  bounded(12);
  bounded(2.5);
  print([matched(4), matched(4.5)]);
  // The receiver is read before the arguments, which may change it.
  d = 12;
  print([d.gcd(d = 8), d]);
  d = 2.5;
  print([attempt(() => d.gcd(d = 6)), d]);
  d = 2.5;
  try {
    print(await d.gcd(await Future(() => ++calls)));
  } on NoSuchMethodError {
    print('NoSuchMethodError after $calls');
  }
  d = 12;
  print(await d.gcd(await Future(() => ++calls)));
  // Arguments that no member of `int` takes: what is missing is the member.
  d = 2.5;
  for (final body in [() => d.isEven(unused: 1), () => d.isOdd<int>(), () => d.gcd(1, unused: 2)]) {
    try {
      print(body());
    } on NoSuchMethodError catch (e) {
      print('$e'.contains('2.5'));
    }
  }
  dynamic nothing;
  print([attempt(() => nothing.isEven), nothing?.isEven]);
  dynamic o = Own();
  print([o.isEven, o.bitLength, o.gcd(4), (o.gcd as Function)(5)]);
  dynamic f = Forwarding();
  print([f.isEven, f.gcd(3)]);
}
