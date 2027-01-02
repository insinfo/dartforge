import 'dart:async';

final saved = <String, Function>{};

String t(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return e is TypeError ? 'TypeError' : '${e.runtimeType}';
  }
}

String result() => 'a';
String parameter(String x) => 'p$x';
int wider(num x) => x.toInt() + 10;
int narrower() => 2;
int optional(int x, [int y = 20]) => x + y;
int fewer(int x) => x + 30;
int more(int x, int y) => x + y;
int named({int a = 1, int b = 40}) => a + b;
T generic<T>(T x) => x;
int text() => 7;
int get called => 2;
int read() => 2;
int order({int b = 0, int a = 0}) => a * 10 + b;

class C {
  static String of() => 'a';
  String method() => 'a';
  int call1() => 50;
}

class D {
  final String y = 'y';
  final int x;
  D(num v) : x = v.toInt();
  D.optional([int v = 60]) : x = v;
  String toString() => 'D $y $x';
}

extension E on int {
  String ext() => 'a';
}

void main() {
  print('main');
  Timer.periodic(Duration(milliseconds: 20), (t) => tick());
}

void tick() {
  print('v2 ${[
    for (final e in saved.entries) '${e.key} ${t(() => e.value())}'
  ].join(', ')}');
}
