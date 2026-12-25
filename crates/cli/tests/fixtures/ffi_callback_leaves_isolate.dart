// A callback that native code calls leaves the isolate: nothing after the native
// call runs, whatever the call returns and however it is made.
import 'dart:ffi';
import 'dart:isolate';

typedef Compare = Int32 Function(Pointer<Void>, Pointer<Void>);
typedef Search = Pointer<Void> Function(Pointer<Void>, Pointer<Void>, Size, Size, Pointer<NativeFunction<Compare>>);

@Native<Void Function(Pointer<Void>, Size, Size, Pointer<NativeFunction<Compare>>)>(symbol: 'qsort')
external void sort(Pointer<Void> data, int count, int size, Pointer<NativeFunction<Compare>> compare);

@Native<Search>(symbol: 'bsearch')
external Pointer<Void> search(
    Pointer<Void> key, Pointer<Void> data, int count, int size, Pointer<NativeFunction<Compare>> compare);

// The address that `bsearch` returns, as an integer.
@Native<IntPtr Function(Pointer<Void>, Pointer<Void>, Size, Size, Pointer<NativeFunction<Compare>>)>(symbol: 'bsearch')
external int searchAddress(
    Pointer<Void> key, Pointer<Void> data, int count, int size, Pointer<NativeFunction<Compare>> compare);

@Native<Pointer<Void> Function(Size, Size)>(symbol: 'calloc')
external Pointer<Void> allocate(int count, int size);

late SendPort port;
int kept = 0;

int leave(Pointer<Void> a, Pointer<Void> b) => Isolate.exit(port, 'left');
int equal(Pointer<Void> a, Pointer<Void> b) => 0;

void work((SendPort, int, bool) start) {
  final (to, how, leaves) = start;
  port = to;
  final data = allocate(2, 1);
  final compare = leaves
      ? Pointer.fromFunction<Compare>(leave, 0)
      : Pointer.fromFunction<Compare>(equal, 0);
  switch (how) {
    case 0:
      sort(data, 2, 1, compare);
    case 1:
      kept = searchAddress(data, data, 1, 1, compare);
    case 2:
      kept = search(data, data, 1, 1, compare).address;
    case 3:
      final call = Native.addressOf<NativeFunction<Search>>(search)
          .asFunction<Pointer<Void> Function(Pointer<Void>, Pointer<Void>, int, int, Pointer<NativeFunction<Compare>>)>();
      kept = call(data, data, 1, 1, compare).address;
    case 4:
      try {
        sort(data, 2, 1, compare);
      } catch (_) {
        port.send('caught');
      }
  }
  port.send('went on');
}

Future<void> main() async {
  for (var how = 0; how < 5; how++) {
    for (final leaves in [true, false]) {
      final messages = <Object?>[];
      final port = ReceivePort();
      final exit = ReceivePort();
      await Isolate.spawn(work, (port.sendPort, how, leaves), onExit: exit.sendPort);
      await for (final message in port) {
        messages.add(message);
        if (messages.length == 1) {
          // What came before the end of the isolate is already in the queue.
          await exit.first;
          await Future<void>.delayed(Duration.zero);
          port.close();
        }
      }
      print('$how $messages');
    }
  }
}
