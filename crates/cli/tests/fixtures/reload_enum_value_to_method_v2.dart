import 'dart:async';

enum E {
  b;

  static Object c() => 'a method';
}

final kept = <Object>[E.b];
final gate = Completer<void>();
late final Future<String> waiting;

Future<String> old() async => '';

void main() {
  print('main');
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() {
  if (!gate.isCompleted) gate.complete();
  waiting.then((r) => print('v2 $kept ${E.c()} | $r'));
}
