import 'dart:async';

enum E { a, b }

const all = E.values;
final gate = Completer<void>();
late final Future<String> waiting;

Future<String> old() async {
  await gate.future;
  return '${E.values} ${all.length} ${E.values.length}';
}

void main() {
  print('main');
  waiting = old();
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v1 ${E.values} ${all.length}');
