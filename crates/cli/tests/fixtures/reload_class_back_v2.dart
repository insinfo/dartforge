import 'dart:async';

final kept = <Object>[];

void main() {
  print('main');
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v2 ${kept.length}');
