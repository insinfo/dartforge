import 'dart:isolate';

final order = <Object?>[];

RawReceivePort named(String name) {
  final port = RawReceivePort();
  port.handler = (Object? m) => order.add(m is List ? '$name ${m[0]}' : '$name $m');
  return port;
}

void ends(int n) {}

void throws(int n) {
  Isolate.current.setErrorsFatal(false);
  throw 'error $n';
}

// A listener that leaves frees its place, and the next one to come takes the first free
// one; one that asks again stays in its place. They are told in the order of the places.
Future<void> main() async {
  final all = [for (final name in 'abcdefg'.split('')) named(name)];
  final [a, b, c, d, e, f, g] = [for (final p in all) p.sendPort];

  // Changes the listeners of an isolate that is stopped and lets it go. The last of them is
  // one more port, whose message says that the others were told.
  Future<void> run(
      String title, void Function(int) work, void Function(Isolate, SendPort) change) async {
    final last = ReceivePort();
    final i = await Isolate.spawn(work, 1, paused: true, onExit: a);
    change(i, last.sendPort);
    i.resume(i.pauseCapability!);
    await last.first;
    print('$title $order');
    order.clear();
  }

  for (final work in [ends, throws]) {
    await run('one free place', work, (i, last) {
      i
        ..addOnExitListener(b, response: 1)
        ..removeOnExitListener(a)
        ..removeOnExitListener(a)
        ..addOnExitListener(c, response: 2)
        ..addOnExitListener(a, response: 3)
        ..addOnExitListener(b, response: 4)
        ..addOnExitListener(last)
        ..addErrorListener(a)
        ..addErrorListener(b)
        ..removeErrorListener(a)
        ..addErrorListener(c)
        ..addErrorListener(b)
        ..addErrorListener(a);
    });
    // Asks again with free places before its own, and some stay free.
    await run('free places that stay', work, (i, last) {
      for (final p in [b, c, d, e, f]) {
        i
          ..addOnExitListener(p, response: 1)
          ..addErrorListener(p);
      }
      i.addOnExitListener(last);
      for (final p in [a, c, e]) {
        i
          ..removeOnExitListener(p)
          ..removeErrorListener(p);
      }
      i
        ..addOnExitListener(d, response: 2)
        ..addOnExitListener(f)
        ..addErrorListener(d)
        ..addOnExitListener(g, response: 3)
        ..addErrorListener(g);
    });
    // The places at the end and then all of them.
    await run('none and again', work, (i, last) {
      for (final p in [b, c, d]) {
        i
          ..addOnExitListener(p, response: 1)
          ..addErrorListener(p);
      }
      for (final p in [b, d, c, a]) {
        i
          ..removeOnExitListener(p)
          ..removeErrorListener(p);
      }
      for (final p in [g, a]) {
        i
          ..addOnExitListener(p, response: 2)
          ..addErrorListener(p);
      }
      i.addOnExitListener(last);
    });
  }
  for (final p in all) {
    p.close();
  }
}
