import 'dart:async';

enum E { b, c }

final kept = <Object>[E.b, E.c];
final gate = Completer<void>();
late final Future<String> waiting;

/// Suspended while the program is reloaded: the rest of the body is the old one.
Future<String> old() async {
  await gate.future;
  return '${E.c} ${identical(E.c, kept[1])}';
}

void main() {
  print('main');
  waiting = old();
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v1 $kept');
