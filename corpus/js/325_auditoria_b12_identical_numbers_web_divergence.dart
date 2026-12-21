// diverge-ddc: identical de NaN, 0.0/-0.0, 1/1.0 e strings montadas segue o JavaScript (semântica web)
// Attacks: `identical` as `===` (d3921f55) on numbers and strings with
// non-nullable static types. NOTE: some lines legitimately differ between the
// VM and any JS compilation (DDC/dart2js runtime identical is also
// `a == null ? b == null : a === b`): NaN, 0.0 vs -0.0, 1 vs 1.0, and built
// strings. Compare dartforge production against
// DARTFORGE_JSPROD_IDENTICAL_NON_NULL=0 (the runtime call), not only the VM.
// Each line is tagged so the divergent ones are recognizable.

bool sameD(double a, double b) => identical(a, b);
bool sameN(num a, num b) => identical(a, b);
bool sameO(Object a, Object? b) => identical(a, b);
bool sameS(String a, String b) => identical(a, b);
bool sameT<T extends Object>(T a, T b) => identical(a, b);

void main() {
  final nan = double.nan;
  final negZero = -0.0;
  print('web-divergent nan: ${sameD(nan, nan)} ${identical(nan, nan)} ${sameT(nan, nan)}');
  print('web-divergent zero: ${sameD(0.0, negZero)} ${sameN(0, negZero)}');
  print('web-divergent int-double: ${sameN(1, 1.0)} ${sameO(1, 1.0)} ${sameT<num>(2, 2.0)}');
  final built = ['a', 'b'].join();
  print('web-divergent string: ${sameS(built, 'ab')} ${sameO(built, 'ab')}');
  print('stable: ${sameD(1.5, 1.5)} ${sameN(3, 3)} ${sameO(3, null)} ${sameS('x', 'x')}');
  print('stable: ${sameO(true, true)} ${sameO(false, 0)} ${sameO('1', 1)} ${sameN(1, 2)}');
  final big = 9007199254740991;
  print('stable: ${sameN(big, big)} ${sameT(big, 9007199254740991)}');
  final o = Object();
  final objs = <Object>[o, Object(), o];
  print('stable: ${sameO(objs[0], objs[2])} ${sameO(objs[0], objs[1])}');
}
