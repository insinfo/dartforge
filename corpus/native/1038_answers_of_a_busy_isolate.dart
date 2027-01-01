// What a busy isolate answers during its event and what waits for the end of it:
// a `ping` or a `kill` with `Isolate.beforeNextEvent` is served when control is back
// in the event loop, after the microtasks and before the next event (N280).
import 'dart:async';
import 'dart:isolate';

const before = Isolate.beforeNextEvent;
const immediate = Isolate.immediate;

void work(SendPort out) {
  final inbox = ReceivePort();
  inbox.listen((message) {
    if (message == 'busy') {
      out.send('busy');
      scheduleMicrotask(() => out.send('microtask'));
      final watch = Stopwatch()..start();
      while (watch.elapsedMilliseconds < 700) {}
      out.send('free');
    } else if (message == 'self') {
      final me = Isolate.current;
      // Its next event is in the queue before the timer.
      inbox.sendPort.send('next event');
      me.ping(out, response: 'before 1', priority: before);
      me.ping(out, response: 'before 2', priority: before);
      me.ping(out, response: 'immediate', priority: immediate);
      Timer.run(() => out.send('timer'));
      scheduleMicrotask(() => out.send('microtask'));
      out.send('end');
    } else {
      out.send(message);
    }
  });
  out.send(inbox.sendPort);
}

/// Runs `requests` once the isolate says `start` and prints all that it sends up to
/// `last`.
Future<void> run(
  String name,
  String start,
  Object? last, [
  void Function(Isolate, SendPort)? requests,
]) async {
  final port = ReceivePort();
  final isolate = await Isolate.spawn(
    work,
    port.sendPort,
    onExit: port.sendPort,
  );
  final seen = <Object?>[];
  await for (final message in port) {
    if (message is SendPort) {
      message.send(start);
      if (start == 'busy') message.send('next event');
      continue;
    }
    seen.add(message);
    if (message == 'busy') requests!(isolate, port.sendPort);
    if (message == last) break;
  }
  isolate.kill(priority: immediate);
  print('$name: $seen');
}

Future<void> main() async {
  await run('ping', 'busy', 'next event', (isolate, port) {
    isolate
      ..ping(port, response: 'before 1', priority: before)
      ..ping(port, response: 'before 2', priority: before)
      ..ping(port, response: 'immediate', priority: immediate);
  });
  await run('ping to itself', 'self', 'timer');
  await run('kill, ping', 'busy', null, (isolate, port) {
    isolate
      ..kill()
      ..ping(port, response: 'before', priority: before);
  });
  await run('ping, kill', 'busy', null, (isolate, port) {
    isolate
      ..ping(port, response: 'before', priority: before)
      ..kill();
  });
}
