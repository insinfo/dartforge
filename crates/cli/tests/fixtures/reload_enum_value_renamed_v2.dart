import 'dart:async';

enum E {
  b,
  a;

  static const c = 7;
}

final kept = <Object>[E.b, E.c];

void main() {
  print('main');
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v2 $kept ${E.a} ${E.a.index} ${E.c}');
