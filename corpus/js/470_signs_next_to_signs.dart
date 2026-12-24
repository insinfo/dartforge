// A minus sign next to another one: `- -x` is a negation of a negation, not
// a decrement (`--x`), and `- -1` must still parse. Every place where the
// emitted JavaScript can put two signs together, with `int`, `double`,
// `-0.0` and the unary minus of a class and of an extension.
// ddc-wrong: dartdevc 3.6.2 writes the constant -0.0 as 0 where it puts its value in place of the name (`1 / -negZero` becomes `1 / -0`, -Infinity); the VM and dart2js keep the sign (Infinity).
import 'dart:math' as math;

class V {
  final int n;
  const V(this.n);
  V operator -() => V(-n);
  @override
  String toString() => 'V($n)';
}

extension Reversed on String {
  String operator -() => split('').reversed.join();
}

const negOne = -1;
const negZero = -0.0;
const negHalf = -0.5;
const v = V(2);

int counter = 5;

int negate(int x) => -x;

int negateTwice(int x) {
  return - -x;
}

double negateDouble(double x) {
  return - -x;
}

String kind(int x) {
  switch (x) {
    case negOne:
      return 'minus one';
    case -2:
      return 'minus two';
    default:
      return 'other ${- -x}';
  }
}

void main() {
  var x = 3;
  print(- -x);
  print(x);
  print(-(-x));
  print(-(--x));
  print(x);
  print(- --x);
  print(x);
  print(- -x.abs());

  print(-negOne);
  print(- -1);
  print(- -negOne);
  print(1 / -negZero);
  print(1 / - -negZero);
  print(-negHalf);
  print(- -negHalf);

  var d = 2.25;
  var z = -0.0;
  print(- -d);
  print(-(-d));
  print(d);
  print(1 / - -z);
  print(1 / -z);
  print(1 / -(-z));

  var a = 10, b = 4;
  print(a - -b);
  print(a - --b);
  print(b);
  print(a-- - b);
  print(a);
  print(a - -1);
  print(a - negOne);
  print(a - - -b);
  print(d - -d);
  print(d - -negHalf);
  print(d - - -1.5);

  var list = [1, 2, 3];
  print(list[- -1]);
  print(list[-negOne]);
  print(list[1 - -1]);
  print(list[- -b - 2]);

  print(negate(-4));
  print(negateTwice(-4));
  print(negateTwice(negOne));
  print(negateDouble(-1.5));
  print(1 / negateDouble(negZero));
  print(kind(-1));
  print(kind(-2));
  print(kind(-3));

  print(-v);
  print(- -v);
  print(-(-v));
  print(-'abc');
  print(- -'abc');

  num n = -x;
  print(- -n);
  print(-n);
  int? y = x > 0 ? -x : null;
  print(- -y!);
  print(-y);

  print(math.pow(negOne, 3));
  print(math.pow(-x, 2));
  print(math.pow(- -x, 3));
  print(-math.pow(-2, 3));

  counter = - -counter;
  print(counter);
  counter -= -1;
  print(counter);
  counter = -counter - -counter;
  print(counter);
}
