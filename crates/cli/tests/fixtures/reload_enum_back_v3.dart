import 'dart:async';

enum E {
  c,
  a,
  b;

  final String x = 'x';
  final String y = 'y';
}

final kept = <Object>[];
final gate = Completer<void>();
late final Future<String> waiting;

Future<String> old() async => '';

void main() {
  print('main');
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() {
  if (!gate.isCompleted) gate.complete();
  final indexes = kept.cast<E>().map((e) => e.index).join(' ');
  waiting.then((r) => print('v3 $kept $indexes ${(kept[0] as E).y} '
      '${identical(kept[0], E.a)} ${identical(kept[2], E.c)} | $r'));
}
