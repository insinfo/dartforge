import 'dart:async';

enum Side { left, right }

final kept = <Object>[Side.left, Side.right];
final gate = Completer<void>();
final waiting = <Future<String>>[];

Future<String> chosen(Side s) async {
  await gate.future;
  return switch (s) { Side.left => 'L', Side.right => 'R' };
}

String report() {
  final now = Side.left;
  if (!kept.contains(now)) kept.add(now);
  return '$kept ${kept[0] == now} ${kept[2] == now} ${now.index}';
}

void main() {
  print('main');
  waiting.addAll(Side.values.map(chosen));
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v3 ${report()}');
