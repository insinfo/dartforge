import 'dart:async';

enum Side { left, right }

final kept = <Object>[Side.left, Side.right];
final gate = Completer<void>();
final waiting = <Future<String>>[];

Future<String> chosen(Side s) async {
  await gate.future;
  return switch (s) { Side.left => 'L', Side.right => 'R' };
}

String report() => '$kept ${kept.length}';

void main() {
  print('main');
  waiting.addAll(Side.values.map(chosen));
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v1 ${report()}');
