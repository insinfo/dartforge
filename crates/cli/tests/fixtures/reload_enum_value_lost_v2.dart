import 'dart:async';

enum Side { right, top }

final gate = Completer<void>();
late final Future<List<String>> pending;

void main() {
  print('main');
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() {
  if (!gate.isCompleted) gate.complete();
  pending.then((r) => print('v2 $r'));
}
