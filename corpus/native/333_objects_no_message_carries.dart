// What `SendPort.send` refuses: the classes marked unsendable (`Future`,
// `Completer`, `Stream`, `Timer`, `Zone`, `Finalizable`), those that inherit
// the mark and the objects a message cannot carry.
import 'dart:async';
import 'dart:developer';
import 'dart:ffi';
import 'dart:io';
import 'dart:isolate';

@pragma('vm:isolate-unsendable')
class Marked {}

class MyTimer implements Timer {
  @override
  void cancel() {}
  @override
  bool get isActive => false;
  @override
  int get tick => 0;
}

class Sub extends MyTimer {}

class Fin implements Finalizable {
  int x = 1;
}

class Holder {
  Object? a;
  Holder(this.a);
}

class MyFuture<T> implements Future<T> {
  @override
  dynamic noSuchMethod(Invocation i) => null;
}

class MyStream extends Stream<int> {
  @override
  StreamSubscription<int> listen(void Function(int)? f,
          {Function? onError, void Function()? onDone, bool? cancelOnError}) =>
      throw 1;
}

enum En { a }

Iterable<int> sy() sync* {
  yield 1;
}

Stream<int> ast() async* {
  yield 1;
}

Future<int> asy() async => 1;

/// The first line, without the private suffix and the path of this file; the
/// VM goes on with the path that keeps the object alive.
String text(Object e) => '$e'
    .split('\n')
    .first
    .replaceAll(RegExp('@[0-9]+'), '')
    .replaceAll(RegExp("'file:[^']*'"), 'this');

void t(String n, Object? Function() f) {
  final port = ReceivePort();
  try {
    port.sendPort.send(f());
    print('$n: sent');
  } on ArgumentError catch (e) {
    print('$n: ${text(e)}');
  } catch (e) {
    print('$n: other $e');
  }
  port.close();
}

void main() async {
  t('Completer', () => Completer<int>());
  t('sync completer', () => Completer<int>.sync());
  t('Future', () => Future.value(1));
  t('async', asy);
  t(
      'list',
      () => [
            1,
            [Future.value(1)]
          ]);
  t('map', () => {'a': Completer<int>()});
  t('holder', () => Holder(Completer<int>()));
  t('record', () => (1, Completer<int>()));
  t('closure', () {
    final c = Completer<int>();
    return () => c;
  });
  t('closure of nothing', () => () => 1);
  t('tear-off', () => Completer<int>().complete);
  t('sync*', sy);
  t('sync* iterator', () => sy().iterator);
  t('sync* mapped', () => sy().map((x) => x));
  t('async*', ast);
  t('Stream', () => Stream.fromIterable([1]));
  t('MyStream', MyStream.new);
  t('controller', () => StreamController<int>());
  t('subscription', () => StreamController<int>().stream.listen((_) {}));
  t('Zone', () => Zone.current);
  t('Zone root', () => Zone.root);
  t('Timer', () => Timer(Duration.zero, () {}));
  t('MyTimer', MyTimer.new);
  t('Sub', Sub.new);
  t('Fin', Fin.new);
  t('MyFuture', () => MyFuture<int>());
  t('ReceivePort', () {
    final p = ReceivePort();
    p.close();
    return p;
  });
  t('RawReceivePort', () {
    final p = RawReceivePort();
    p.close();
    return p;
  });
  t('SendPort', () {
    final p = ReceivePort();
    p.close();
    return p.sendPort;
  });
  t('Pointer', () => nullptr);
  t('Pointer addr', () => Pointer<Int32>.fromAddress(8));
  t('DynamicLibrary', () => DynamicLibrary.process());
  t('Finalizer', () => Finalizer<int>((_) {}));
  t('NativeFinalizer', () => NativeFinalizer(nullptr));
  t('WeakReference', () => WeakReference(Holder(1)));
  t('Expando', () => Expando<int>());
  t('Capability', () => Capability());
  t('Isolate', () => Isolate.current);
  t('Stopwatch', () => Stopwatch());
  t('enum', () => En.a);
  t('Type', () => Completer<int>);
  t('StackTrace', () => StackTrace.current);
  t('RegExp', () => RegExp('a'));
  t('user tag', () => UserTag('t'));
  t('finished iterator', () {
    final i = sy().iterator;
    while (i.moveNext()) {}
    return i;
  });
  t('marked', Marked.new);
  t('socket', () => stdin);
  try {
    await Isolate.run(() => Completer<int>());
    print('run ok');
  } catch (e) {
    print('run ${e.runtimeType}');
  }
  final c = Completer<int>();
  try {
    await Isolate.run(() => c.isCompleted ? 1 : 2);
    print('spawn ok');
  } catch (e) {
    print('spawn ${e.runtimeType} ${text(e)}');
  }
}
