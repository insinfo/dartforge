import 'dart:async';

const x = [1];

class A {
  static const y = x;
}

class B {
  static const x = [2];
}

final gate = Completer<void>();
late final Future<String> waiting;

Future<String> old() async => '';

void main() {
  print('main');
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() {
  if (!gate.isCompleted) gate.complete();
  waiting.then((r) => print('v2 ${A.y} ${B.x} | $r'));
}
