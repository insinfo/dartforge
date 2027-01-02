import 'dart:async';

enum E { a, b, c }

final kept = <Object>[E.a, E.b, E.c];
final gate = Completer<void>();
late final Future<String> waiting;

/// Suspended while the program is reloaded: the rest of the body is the old one.
Future<String> old() async {
  await gate.future;
  return '${E.a} ${identical(E.a, kept[0])}';
}

void main() {
  print('main');
  waiting = old();
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v1 $kept');
