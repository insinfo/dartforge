// ddc-wrong: UP84, dartdevc 3.6.2 names a local variable `dart` or `core` as written, which hides the module of its runtime: the interpolation then fails (`dart.strSafe` is not a function, or `core` is read before its initialization); dartdevc 3.14.5, the VM and dart2js are right.
// Local variables, parameters and functions named like the modules and
// helpers of the generated JavaScript are plain Dart names.
int count([int n = 1]) => n;

String core(int core) => 'core $core';

int dartx(int Function([int]) dart) => dart() + dart(2);

class _interceptors {
  final int dart;
  _interceptors(this.dart);
  int get core => dart * 2;
}

void main() {
  final dart = count;
  print('${dart()} ${dart(2)}');
  var dartx = 3, core = 4.5, L$main = [1, 2];
  print('$dartx $core ${L$main} ${L$main.length}');
  print(core.toString());
  print(dartx.isOdd);
  final t = _interceptors(7);
  print('${t.dart} ${t.core} ${dartx.bitLength}');
  print(globalNames(dart));
}

String globalNames(int Function([int]) dart) {
  var self = 1, window = 2, globalThis = 3, undefined = 4, arguments = 5;
  return '${dartx(dart)} $self $window $globalThis $undefined $arguments';
}
