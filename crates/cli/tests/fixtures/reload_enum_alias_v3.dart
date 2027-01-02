import 'dart:async';

enum E { a, b }

const alias = E.a;
final saved = alias;

void main() {
  print('main');
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() =>
    print('v3 $saved ${identical(saved, alias)} ${identical(alias, E.a)}');
