import 'dart:async';

enum Side { left, right, top }

/// These two leave the program: what the list keeps still runs their bodies.
String expression(Side x) => switch (x) {
      Side.left => 'L',
      Side.right => 'R',
      Side.top => 'T'
    };

String statement(Side x) {
  switch (x) {
    case Side.left:
      return 'L';
    case Side.right:
      return 'R';
    case Side.top:
      return 'T';
  }
}

final kept = <String Function(Side)>[expression, statement];

void main() {
  print('main');
  Timer.periodic(Duration(milliseconds: 25), (t) => tick());
}

void tick() {
  final all = [Side.left, Side.right, Side.top];
  print('v1 ${[for (final f in kept) all.map(f).join()]} ${Side.left.index}');
}
