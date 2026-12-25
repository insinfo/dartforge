// W3: which timers and microtasks run together when several deadlines have
// already passed, in a module whose loop returns to the host between them. The
// callbacks keep the thread busy, so the order does not depend on the host.
import 'dart:async';

final log = <String>[];

void busy(int ms) {
  final watch = Stopwatch()..start();
  while (watch.elapsedMilliseconds < ms) {}
}

Timer at(int ms, String name, [void Function()? then]) =>
    Timer(Duration(milliseconds: ms), () {
      log.add(name);
      scheduleMicrotask(() => log.add('$name.m'));
      then?.call();
    });

Future<void> show(String name) async {
  await Future<void>.delayed(const Duration(milliseconds: 100));
  print('$name: ${log.join(' ')}');
  log.clear();
}

Future<void> main() async {
  await show('start');

  at(1, 'one');
  at(0, 'zero');
  scheduleMicrotask(() => log.add('micro'));
  busy(10);
  at(0, 'zero2');
  await show('expired before the first turn');

  at(1, 'a', () {
    at(0, 'zero');
    at(0, 'zero2');
  });
  at(1, 'b');
  busy(10);
  await show('created by an expired one');

  at(5, 'a');
  busy(15);
  at(0, 'zero');
  at(5, 'b');
  busy(20);
  await show('a timer without a delay between two');

  late final Timer victim;
  at(1, 'a', () => victim.cancel());
  victim = at(1, 'victim');
  final zero = at(0, 'zero');
  at(0, 'zero2');
  zero.cancel();
  busy(10);
  await show('canceled');

  // The host waits here: the timers expire while the module is suspended.
  at(10, 'a', () => busy(30));
  at(20, 'b');
  at(30, 'c', () => at(0, 'inner'));
  at(80, 'd');
  await Future<void>.delayed(const Duration(milliseconds: 100));
  await show('expired during a callback');

  var ticks = 0;
  Timer.periodic(const Duration(milliseconds: 10), (timer) {
    ticks++;
    if (ticks == 1) busy(35);
    log.add(timer.tick >= ticks ? 'tick' : 'tick ${timer.tick} < $ticks');
    if (ticks == 3) timer.cancel();
  });
  at(15, 'between');
  await show('periodic');

  scheduleMicrotask(() => log.add('last microtask'));
  Timer.run(() {
    print('last: ${log.join(' ')}');
    throw StateError('ends the program');
  });
  Timer.run(() => print('unreachable'));
}
