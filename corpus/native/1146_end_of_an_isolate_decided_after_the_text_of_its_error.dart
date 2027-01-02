import 'dart:async';
import 'dart:isolate';

/// An error whose text runs [end].
class Failure {
  Failure(this.end);
  final void Function() end;

  @override
  String toString() {
    print('text');
    end();
    return 'the text';
  }
}

void worker((int, SendPort) m) {
  final i = Isolate.current, port = m.$2;
  // The last one goes on too, but its message and this text have no order.
  if (m.$1 != 8) Timer.run(() => print('goes on'));
  switch (m.$1) {
    case 0:
      throw Failure(() {});
    case 1:
      throw Failure(() => i.setErrorsFatal(false));
    case 2:
      throw Failure(() => i.addErrorListener(port));
    case 3:
      i.addErrorListener(port);
      throw Failure(() => i.removeErrorListener(port));
    case 4:
      i.setErrorsFatal(false);
      throw Failure(() => i.setErrorsFatal(true));
    case 5:
      i
        ..setErrorsFatal(false)
        ..addErrorListener(port);
      throw Failure(() => i.setErrorsFatal(true));
    case 6:
      i.setErrorsFatal(false);
      throw Failure(() => i.kill());
    case 7:
      throw Failure(() => throw 'no text');
    case 8:
      i
        ..setErrorsFatal(false)
        ..addErrorListener(port);
      throw Failure(() => throw 'no text');
  }
}

// The text of an error is made before its listeners are looked for and before it is known
// whether it ends the isolate. One that nobody hears is described again to be written.
Future<void> main() async {
  for (var n = 0; n < 9; n++) {
    final port = ReceivePort();
    await Isolate.spawn(worker, (n, port.sendPort), onExit: port.sendPort);
    await for (final m in port) {
      print('$n ${m is List ? m[0] : m}');
      if (m == null) break;
    }
  }
  print('the program');
  Isolate.current.setErrorsFatal(false);
  Timer.run(() => print('not here'));
  throw Failure(() => Isolate.current.setErrorsFatal(true));
}
