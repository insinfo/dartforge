import 'dart:typed_data';
double minus() => DateTime.now().year > 0 ? -0.0 : 1.5;
double zero() => DateTime.now().year > 0 ? 0.0 : 1.5;
int negate(int a) => -a;
int one() => DateTime.now().year > 0 ? 1 : 2;
void main() {
  print('sum ${(minus() + 0.0).isNegative} ${(0.0 + minus()).isNegative} ${(minus() + zero()).isNegative} ${(minus() + 0).isNegative} ${(minus() - -0.0).isNegative}');
  var n = one() - 1;
  print('text $n ${minus()} ${negate(n)} ${-n}');
  print('toString ${minus().toString()} ${(-n).toString()}');
  print(-n);
  if (bool.fromEnvironment('a')) print('then');
  print('after');
  try { var v = bool.fromEnvironment('a'); print(v); } catch (e) { print(e); }
  Object b = ByteData(4), u = ByteData(4).asUnmodifiableView(), f = Uint8List(4).buffer;
  print('$b $u $f ${b.runtimeType} ${u.runtimeType} ${f.runtimeType}');
  print(b); print(u); print(f); print([b, f]);
}
