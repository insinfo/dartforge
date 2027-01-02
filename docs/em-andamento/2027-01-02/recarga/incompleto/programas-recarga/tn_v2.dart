import 'dart:async';

String here() {
  final line = '${StackTrace.current}'.split('\n')[1];
  return RegExp(r'#1 +(.*) \(').firstMatch(line)![1]!;
}

String f(String x) => here();

class C {
  final String name;
  C.of(String x) : name = here();
  static String m(String x) => here();
  static String s(String x) => (() => here())();
}

void main() {
  print('main');
  Timer.periodic(Duration(milliseconds: 20), (t) => tick());
}

void tick() {
  print('v2 ${f('a')}, ${C.m('a')}, ${C.of('a').name}, ${C.s('a')}');
}
