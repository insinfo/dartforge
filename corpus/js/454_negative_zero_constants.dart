// ddc-wrong: dartdevc 3.6.2 canonicalizes constant objects, lists and maps in JavaScript Maps, whose keys do not separate -0.0 from 0.0, so a constant with -0.0 created after the one with 0.0 becomes it (1 / x gives Infinity); the VM and dart2js keep both constants.
// A constant holding `-0.0` is not the one holding `0.0`: `1 / x` keeps its
// sign whatever constant was created first. `NaN` is one constant.
class C {
  final double d;
  const C(this.d);
}

class P {
  final Object a, b;
  const P(this.a, this.b);
}

const zero = 0.0;
const minusZero = -0.0;

String sign(double x) => x.isNaN ? 'NaN' : (1 / x).toString();

void main() {
  // Objects.
  print('${sign(const C(0.0).d)} ${sign(const C(-0.0).d)}');
  print('${sign(const C(zero).d)} ${sign(const C(minusZero).d)} ${sign(const C(-zero).d)}');
  print(identical(const C(0.0), const C(-0.0)));
  print(identical(const C(-0.0), const C(minusZero)));
  print(sign((const P(C(0.0), -0.0).b) as double));
  print(identical(const P(C(0.0), 1), const P(C(-0.0), 1)));
  // Lists.
  print('${sign(const [0.0][0])} ${sign(const [-0.0][0])}');
  print('${sign(const <double>[1, 0.0][1])} ${sign(const <double>[1, -0.0][1])}');
  print(identical(const [0.0], const [-0.0]));
  print(identical(const [-0.0], const [minusZero]));
  // Map values.
  print('${sign(const {'a': 0.0}['a']!)} ${sign(const {'a': -0.0}['a']!)}');
  print(identical(const {'a': 0.0}, const {'a': -0.0}));
  // Sets and map keys holding objects with -0.0.
  print(const {C(0.0), C(-0.0)}.length);
  print(identical(const {C(0.0)}, const {C(-0.0)}));
  print(sign(const {C(0.0): 1, C(-0.0): 2}.keys.last.d));
  // Records.
  print('${sign(const (0.0, 1).$1)} ${sign(const (-0.0, 1).$1)}');
  print(identical(const (0.0, 1), const (-0.0, 1)));
  print(identical(const (x: -0.0), const (x: minusZero)));
  // NaN is one constant.
  print(identical(const C(double.nan), const C(0.0 / 0.0)));
  print(identical(const [double.nan], const [double.nan]));
  print(identical(const (double.nan,), const (double.nan,)));
  print(sign(const C(double.nan).d));
}
