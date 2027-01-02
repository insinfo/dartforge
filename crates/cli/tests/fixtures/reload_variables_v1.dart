import 'dart:async';
import 'dart:isolate';

String t(Function f) {
  try {
    return '${f()}';
  } on TypeError {
    return 'TypeError';
  } on NoSuchMethodError {
    return 'NoSuchMethodError';
  } catch (e) {
    return '$e'.split(':').first;
  }
}

/// The closures of the first version.
late Map<String, Function> old;
String run(String name) => t(old[name]!);

int shared = 1;
int misfit = 6;
int back = 6;
int three = 5;
int split = 6;
int? given;
final kept = 5;
late final int fixed;
late int unread;
int? started;
List<int> items = [1];

class C {
  static int count = 3;
}

void first() {
  fixed = 4;
  old = {
    'shared++': () => ++shared,
    'shared': () => shared,
    'misfit++': () => ++misfit,
    'misfit': () => misfit,
    'back': () => back,
    'three': () => three,
    'split': () => split,
    'split++': () => ++split,
    'given': () => given,
    'given=': () => given = 5,
    'final': () => kept + fixed,
    'unread=': () => unread = 7,
    'unread': () => unread,
    'started': () => started,
    'items': () => items.length,
    'count': () => ++C.count,
  };
}

String? r1;
String state() => r1 ??= 'v1 ${[
      run('shared++'),
      run('shared'),
      run('misfit++'),
      run('misfit'),
      run('back'),
      run('three'),
      run('final'),
      run('unread'),
      run('started'),
      run('items'),
      run('count'),
      run('split++'),
      run('given='),
    ].join(', ')}';

void worker(SendPort main) {
  first();
  final port = ReceivePort();
  port.listen((_) => main.send(state()));
  main.send(port.sendPort);
}

SendPort? other;
String reply = '';

void main() {
  print('main');
  first();
  final port = ReceivePort();
  port.listen((m) => m is SendPort ? other = m : reply = m as String);
  Isolate.spawn(worker, port.sendPort);
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

/// The other isolate has variables of its own, with the same values.
void tick() {
  final mine = state();
  if (reply.startsWith(mine.substring(0, 3))) {
    print(reply == mine ? '$mine | same' : '$mine | $reply');
  }
  other?.send(null);
}
