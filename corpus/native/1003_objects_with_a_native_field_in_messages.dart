// An object that holds a pointer of the runtime is not copied: an open file, a
// `SecurityContext`, a zlib filter, a class of the program with a native field. The
// error is that of the VM in each way to send.
import 'dart:async';
import 'dart:io';
import 'dart:isolate';
import 'dart:nativewrappers';

base class Native extends NativeFieldWrapperClass1 {}

base class Below extends Native {}

class Holder {
  Holder(this.value);
  final Object value;
}

// The first line, which the VM follows with the way to the object, and without the
// folder of the program and the number of a private library.
String text(Object e) => '${e.runtimeType} $e'.split('\n').first.replaceAll(RegExp(r"@\d+|(?<=Library:'file:)[^']*/"), '');

Future<void> check(String name, Object value) async {
  for (final wrapped in [value, [value], Holder(value), () => value]) {
    final port = ReceivePort();
    try {
      port.sendPort.send(wrapped);
      print('$name sent ${wrapped is Holder ? wrapped.value : ''}');
    } catch (e) {
      print('$name ${text(e)}');
    }
    port.close();
  }
  try {
    await Isolate.run(() => value.hashCode);
    print('$name ran');
  } catch (e) {
    print('$name run ${text(e)}');
  }
  try {
    await Isolate.spawn((Object message) {}, value);
    print('$name spawned');
  } catch (e) {
    print('$name spawn ${text(e)}');
  }
}

Object made(int kind) => switch (kind) {
      0 => Native(),
      1 => SecurityContext(),
      2 => RawZLibFilter.inflateFilter(),
      3 => Completer<int>(),
      4 => Finalizer<int>((_) {}),
      _ => RawReceivePort()..close(),
    };

void leave((SendPort, int) message) {
  try {
    Isolate.exit(message.$1, made(message.$2));
  } catch (e) {
    message.$1.send('$e');
  }
}

Future<void> main() async {
  final dir = Directory.systemTemp.createTempSync('dartforge_1003');
  final file = File('${dir.path}/a')..writeAsStringSync('abc');
  final open = file.openSync();
  await check('open file', open);
  print(open.readSync(3));
  open.closeSync();
  await check('context', SecurityContext());
  await check('deflate', RawZLibFilter.deflateFilter());
  await check('inflate', RawZLibFilter.inflateFilter());
  await check('native', Native());
  await check('below', Below());
  print(await Isolate.run(() => file.readAsStringSync()));
  dir.deleteSync(recursive: true);

  for (var kind = 0; kind < 6; kind++) {
    final port = ReceivePort();
    await Isolate.spawn(leave, (port.sendPort, kind));
    print('exit $kind: ${await port.first}');
    try {
      await Isolate.run(() => made(kind));
    } catch (e) {
      print('run $kind: ${e.runtimeType} ${'$e'.split('\n').last.replaceFirst('Invalid argument: ', '')}');
    }
  }
}
