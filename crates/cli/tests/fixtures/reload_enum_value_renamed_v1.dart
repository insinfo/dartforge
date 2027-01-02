import 'dart:async';

enum E {
  b,
  c;

  static const a = 1;
}

final kept = <Object>[E.b, E.c];

void main() {
  print('main');
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v1 $kept ${E.a} ${E.c.index}');
