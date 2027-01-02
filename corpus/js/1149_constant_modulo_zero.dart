// The `%` of two `double` constants gives no negative zero.
class Positive {
  final double inverse;
  const Positive(double a, double b)
      : inverse = 1.0 / (a % b),
        assert(1.0 / (a % b) > 0, 'negative zero');
}

class Same {
  final bool value;
  const Same() : value = identical(-4.0 % 2.0, 0.0);
}

const made = [
  Positive(-4.0, 2.0),
  Positive(-4.0, -2.0),
  Positive(-0.0, 2.0),
  Positive(-5.0, 2.0),
];

void main() {
  print([for (final p in made) p.inverse > 1 ? 'infinite' : 'one']);
  print(const Same().value);
  print(const [1.0 / (-4.0 % 2.0) > 0 ? 'positive' : 'negative']);
}
