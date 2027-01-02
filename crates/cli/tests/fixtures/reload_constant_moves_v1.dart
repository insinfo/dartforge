import 'dart:async';

const x = [1];

class A {
  static const y = x;
  static const x = [2];
}

class B {}

final gate = Completer<void>();
late final Future<String> waiting;

Future<String> old() async {
  await gate.future;
  return '${A.y}';
}

void main() {
  print('main');
  waiting = old();
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v1 ${A.y}');
