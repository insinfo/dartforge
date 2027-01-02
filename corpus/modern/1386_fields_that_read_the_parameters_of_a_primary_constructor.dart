// requer-dart: 3.13
// The initializer of a field reads the parameters of a primary constructor, and only what
// it reaches is evaluated in a constant. A constructor that redirects to the primary one
// does not evaluate them.

class const P(int x) {
  final int half = 8 ~/ x;
  final Object rest = x > 1 ? x : 'a'.isEmpty;
  final Object? skipped = x > 0 ? 'kept' : 'a'.codeUnits[x];

  const P.four() : this(4);
}

class const Generic<T>(T value) {
  final Object? copy = value;
  final bool isInt = value is int;
}

enum const Size(int scale) {
  small(1),
  big(4),
  other.two();

  const Size.two() : this(2);

  final int area = scale * scale;
  final int part = 8 ~/ scale;
}

enum Color {
  red,
  green;

  static Color last = green;
  static Color pick() => last;
}

const p = P(2);
const color = true ? Color.red : Color.last;
const Color short = true ? .green : .last;
const Color called = true ? .red : .pick();

void main() {
  print([p.half, p.rest, p.skipped]);
  print([
    identical(p, const P(2)),
    identical(p, const P(1 + 1)),
    identical(p, const P(4)),
    identical(const P.four(), const P(4)),
  ]);
  print([const Generic<num>(3).copy, const Generic<num>(3.5).isInt]);
  print([for (final s in Size.values) '${s.area} ${s.part}']);
  print([color, short, called]);
  print({const P(1 + 1): 'same'}[p]);
  try {
    print(P(0).half);
  } on UnsupportedError {
    print('fails');
  }
}
