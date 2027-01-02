// In a constant expression `identical` compares two numbers by their bits: `NaN` is
// itself, the two zeros differ, and an `int` is never a `double`.
const none = 0.0 / 0.0;

const same = [
  identical(none, none),
  identical(none, double.nan),
  identical(0.0, -0.0),
  identical(0, 0.0),
  identical(1, 1.0),
  identical(1.5, 1.5),
  identical(double.infinity, 1 / 0),
  identical([none], [double.nan]),
];

const chosen = {
  if (identical(none, none)) 'nan': 1,
  if (identical(0.0, -0.0)) 'zero': 2,
  if (!identical(1, 1.0)) 'one': 3,
};

class Exact {
  final num value;
  const Exact(this.value) : assert(!identical(value, 1.0));
}

void main() {
  print(same);
  print(chosen);
  print(const Exact(1).value);
}
