// Numbers thrown and not caught in an isolate (N144): the boxed `double` or large
// `int` reaches the error listener also when the collector runs while the
// stack trace is made.
import 'dart:async';
import 'dart:isolate';

void numbers(SendPort port) {
  Isolate.current.setErrorsFatal(false);
  for (var i = 0; i < 20; i++) {
    Timer.run(() => throw i + 0.5);
    Timer.run(() => throw 0x7000000000000000 + i);
  }
}

Future<void> main() async {
  final errors = ReceivePort(), exit = ReceivePort();
  final seen = <String>[];
  errors.listen((e) => seen.add((e as List)[0] as String));
  await Isolate.spawn(numbers, errors.sendPort,
      onError: errors.sendPort, onExit: exit.sendPort);
  await exit.first;
  await Future<void>.delayed(Duration.zero);
  errors.close();
  print(seen);
}
