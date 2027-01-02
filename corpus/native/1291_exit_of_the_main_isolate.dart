import 'dart:async';
import 'dart:io';
import 'dart:isolate';

class Failure {
  Failure(this.last);
  final int last;
  var texts = 0;

  @override
  String toString() {
    print('text ${++texts} of $last');
    if (texts == last) Isolate.exit();
    return 'failure';
  }
}

void fails(int last) => throw Failure(last);

// `Isolate.exit` on the main isolate ends the program as a `kill` does: no `finally` runs,
// nothing else does, and the code is the one of an error, whatever `exitCode` says.
Future<void> main() async {
  // First, in the text of an error that ends another isolate, when it is asked for again
  // to be written.
  final end = ReceivePort();
  await Isolate.spawn(fails, 2, onExit: end.sendPort);
  print(await end.first);
  exitCode = 3;
  Timer.run(() => print('not here'));
  scheduleMicrotask(() {
    print('a microtask');
    try {
      Isolate.exit();
    } catch (e) {
      print('not caught');
    } finally {
      print('nor here');
    }
  });
  print('the program');
}
