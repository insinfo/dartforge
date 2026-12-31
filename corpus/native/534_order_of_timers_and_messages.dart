// The VM sends the isolate one message for each timer without a delay, when it is
// created, and one for the timers that expired: it runs all of them, in order, up
// to the first one without a delay. The messages of a port come in between by the
// instant of their arrival, and a timer created by a timer is only known when the
// whole message ends.
import 'dart:async';
import 'dart:io';
import 'dart:isolate';

final log = <String>[];

void busy(int ms) => sleep(Duration(milliseconds: ms));

Timer at(int ms, String name, [void Function()? then]) =>
    Timer(Duration(milliseconds: ms), () {
      log.add(name);
      scheduleMicrotask(() => log.add('$name.m'));
      then?.call();
    });

Future<void> show(String name) async {
  await Future<void>.delayed(const Duration(milliseconds: 80));
  print('$name: ${log.join(' ')}');
  log.clear();
}

Future<void> main() async {
  final port = ReceivePort();
  port.listen((m) {
    log.add('msg$m');
    scheduleMicrotask(() => log.add('msg$m.m'));
  });
  final send = port.sendPort.send;
  await show('start');

  send(1);
  at(0, 'zero');
  send(2);
  at(1, 'one');
  busy(10);
  send(3);
  await show('messages around a timer');

  at(0, 'zero', () {
    send(4);
    at(0, 'inner');
    send(5);
  });
  await show('sent by a timer');

  at(5, 'a');
  at(15, 'b');
  busy(10);
  send(6);
  busy(20);
  await show('a message between two expired');

  at(5, 'a', () => send(7));
  at(15, 'b');
  busy(30);
  await show('a message sent by the first');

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
  send(8);
  await show('a timer without a delay between two');

  late final Timer victim;
  at(1, 'a', () => victim.cancel());
  victim = at(1, 'victim');
  final zero = at(0, 'zero');
  at(0, 'zero2');
  zero.cancel();
  busy(10);
  await show('cancelled');

  port.close();
}
