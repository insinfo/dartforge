import 'dart:async';

enum E { b }

const alias = E.b;
final saved = alias;

void main() {
  print('main');
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() =>
    print('v2 $saved ${identical(saved, alias)} ${identical(alias, E.b)}');
