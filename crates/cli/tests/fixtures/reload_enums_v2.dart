import 'dart:async';

enum Side { top, right, left }

final kept = <String Function(Side)>[];

void main() {
  print('main');
  Timer.periodic(Duration(milliseconds: 25), (t) => tick());
}

void tick() {
  final all = [Side.left, Side.right, Side.top];
  print('v2 ${[for (final f in kept) all.map(f).join()]} ${Side.left.index}');
}
