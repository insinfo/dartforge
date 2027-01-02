// The functions have parameters of another type in the second version.
import 'dart:async';

String here() {
  final line = '${StackTrace.current}'.split('\n')[1];
  return RegExp(r'#1 +(.*) \(').firstMatch(line)![1]!;
}

String f(int x) => here();

class C {
  final String name;
  C.of(int x) : name = here();
  static String m(int x) => here();
  static String s(int x) => (() => here())();
}

void main() {
  print('main');
  Timer.periodic(Duration(milliseconds: 20), (t) => tick());
}

void tick() {
  print('v1 ${f(1)}, ${C.m(1)}, ${C.of(1).name}, ${C.s(1)}');
}
