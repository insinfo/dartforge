// Function literals inside a `switch` expression of a constructor
// initializer: in the value, in a case body and in a nested `switch`
// expression, in a plain initializer list and after an `assert`. The front
// end turns function literals back on there (`parseSwitchExpression`), as it
// does inside arguments and collections; only the pattern and the guard go
// without them.
class Plain {
  final int Function() body;
  final int value;
  final int Function() nested;
  Plain(int s)
      : body = switch (s) {
          int n when n > 0 => () => n * 10,
          _ => () => 0,
        },
        value = switch (() => s + 1) {
          var f => f(),
        },
        nested = switch (s) {
          _ => switch (s) {
              _ => () => s + 100,
            },
        } {
    print('plain ${body()} $value ${nested()}');
  }
}

class Asserted {
  final int Function() body;
  final int value;
  final int Function() nested;
  Asserted(int s)
      : assert(s > 0),
        body = switch (s) {
          int n => () => n * 20,
        },
        value = switch (() => s * 3) {
          var f => f(),
        },
        nested = switch (s) {
          var n => switch (n) {
              _ => () => n + 200,
            },
        };
}

void main() {
  Plain(1);
  Plain(-1);
  final a = Asserted(2);
  print('asserted ${a.body()} ${a.value} ${a.nested()}');
}
