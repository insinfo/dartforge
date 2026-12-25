// ddc-wrong: dartdevc 3.6.2 writes the constant -0.0 of a constant list as 0; the VM and dart2js keep the sign.
// An integer literal in a `double` context is the double of its exact value,
// of any size: above 2^63 in hexadecimal, above 64 bits, and `-0`.
import 'dart:async';

double? none() => null;
double half() => 0.5;

void show(String name, double? v) =>
    print('$name ${v!.toStringAsExponential()} ${v.isNegative} ${v > 0.75}');

class D {
  final double v;
  const D(this.v);
}

class Defaults {
  final double? v;
  final double w;
  const Defaults([this.v = 100000000000000000000, this.w = -0]);
}

class Inherits extends Defaults {
  const Inherits([super.v, super.w]);
}

enum E {
  hex(0x8000000000000000),
  zero(-0),
  wide(0x20000000000000000);

  final double v;
  const E(this.v);
}

const double top = 0x8000000000000000;
const List<double> values = [
  -0,
  1,
  9007199254740992,
  9223372036854775808,
  -9223372036854775808,
  0x8000000000000000,
  100000000000000000000,
  0x20000000000000000,
];
double field = -0x8000000000000000;

void named({double? v = 0x8000000000000000}) => show('named', v);
FutureOr<double> futureOr() => 100000000000000000000;
T bound<T extends double>(T v) => v;

void main() {
  show('variable', 0x8000000000000000);
  show('static', field);
  show('const', top);
  for (final v in values) {
    show('constant list', v);
  }
  // Many elements: the literal comes out of a table.
  for (final v in <double>[
    -0, 1, 9007199254740992, 9223372036854775808, -9223372036854775808, //
    0x8000000000000000, 100000000000000000000, 0x20000000000000000,
    -0x8000000000000000, -100000000000000000000, 0, -1, 2, 3, 4, 5,
  ]) {
    show('list', v);
  }
  for (final e in E.values) {
    show(e.name, e.v);
  }
  show('default', const Defaults().v);
  show('default zero', const Defaults().w);
  show('inherited default', const Inherits().v);
  show('inherited zero', Inherits().w);
  named();
  show('if null', none() ?? 9223372036854775808);
  show('if null', none() ?? -0);
  show('future or', futureOr() as double);
  show('bound', bound(0x8000000000000000));
  show('map', <String, double>{'a': 100000000000000000000}['a']);
  show('product', half() * 0x4000000000000000);
  show('conditional', half() > 1 ? 0.5 : 100000000000000000000);
  double? late;
  late ??= -0;
  show('assigned', late);
  print(identical(const D(0x8000000000000000), const D(9223372036854775808)));
  print(identical(
      const D(100000000000000000000), const D(0x56BC75E2D63100000)));
  print(identical(const D(-0), const D(-0)));
  print(switch (half() * 2 * 0x4000000000000000) {
    0x4000000000000000 => 'pattern',
    0x8000000000000000 => 'whole',
    _ => 'none',
  });
}
