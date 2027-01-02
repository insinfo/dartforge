import 'dart:async';

enum Side { right }

final kept = <Object>[];
final gate = Completer<void>();
final waiting = <Future<String>>[];

Future<String> chosen(Side s) async {
  await gate.future;
  return switch (s) { Side.right => 'R' };
}

String report() => '$kept ${kept.length}';

void main() {
  print('main');
  waiting.addAll(Side.values.map(chosen));
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() {
  if (!gate.isCompleted) gate.complete();
  Future.wait(waiting).then((r) => print('v5 ${report()} $r'));
}
