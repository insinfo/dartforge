import 'dart:async';

final kept = <Object>[];
final gate = Completer<void>();
late final Future<String> waiting;

Future<String> old() async => '';

void main() {
  print('main');
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v2 $kept');
