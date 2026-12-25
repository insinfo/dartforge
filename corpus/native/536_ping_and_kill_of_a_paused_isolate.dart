// `ping` and `kill` with `Isolate.beforeNextEvent` (N153): a paused isolate has
// no next event, so both wait for the resume; with `Isolate.immediate` they do
// not. The timers that expired meanwhile run after them, in order.
import 'dart:async';
import 'dart:isolate';

final log = <String>[];

void at(int ms, String name, [void Function()? then]) =>
    Timer(Duration(milliseconds: ms), () {
      log.add(name);
      scheduleMicrotask(() => log.add('$name.m'));
      then?.call();
    });

void worker(SendPort main) {
  final port = ReceivePort();
  port.listen((message) {
    if (message == 'arm') {
      at(60, 'a');
      at(0, 'zero');
      at(100, 'b', () => at(0, 'inner'));
      at(80, 'c');
      Timer.periodic(const Duration(milliseconds: 70), (timer) {
        log.add('tick');
        timer.cancel();
      });
      scheduleMicrotask(() => log.add('micro'));
      Timer.run(() => main.send('armed'));
    } else if (message == 'log') {
      main.send(log.join(' '));
      log.clear();
    } else {
      main.send('got $message');
      scheduleMicrotask(() => main.send('$message.m'));
      log.add('msg$message');
    }
  });
  main.send(port.sendPort);
}

const pause = Duration(milliseconds: 200);

Future<void> main() async {
  final port = ReceivePort(), exit = ReceivePort();
  final received = [];
  final first = Completer<SendPort>();
  var armed = Completer<void>();
  port.listen((m) {
    if (m is SendPort) {
      first.complete(m);
    } else if (m == 'armed') {
      armed.complete();
    } else {
      received.add(m);
    }
  });
  final isolate = await Isolate.spawn(
    worker,
    port.sendPort,
    onExit: exit.sendPort,
  );
  final send = (await first.future).send;
  var ended = false;
  final end = exit.first.then((_) => ended = true);

  Future<void> show(String name) async {
    await Future<void>.delayed(pause);
    print('$name: $received${ended ? ' ended' : ''}');
    received.clear();
  }

  void ping(String name, int priority) =>
      isolate.ping(port.sendPort, response: name, priority: priority);

  ping('immediate', Isolate.immediate);
  ping('next', Isolate.beforeNextEvent);
  await show('idle');

  var resume = isolate.pause();
  send(1);
  ping('next 1', Isolate.beforeNextEvent);
  ping('immediate', Isolate.immediate);
  ping('next 2', Isolate.beforeNextEvent);
  await show('paused');
  isolate.resume(resume);
  await show('resumed');

  armed = Completer();
  send('arm');
  await armed.future;
  resume = isolate.pause();
  send(2);
  await show('timers of a paused one');
  isolate.resume(resume);
  await Future<void>.delayed(pause);
  send('log');
  await show('and resumed');

  resume = isolate.pause();
  final other = isolate.pause();
  send(3);
  isolate.kill();
  ping('after the kill', Isolate.beforeNextEvent);
  await show('killed while paused');
  isolate.resume(resume);
  await show('one of the two pauses');
  isolate.resume(other);
  await end;
  await show('resumed again');
  port.close();
}
