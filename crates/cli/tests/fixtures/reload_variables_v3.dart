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

num shared = 0;
String misfit = 'a';
int back = 1;
int three = 1;
int split = 6;
int? given;
final num kept = 6.5;
late final Object fixed;
late num unread;
int? started = 8;
List<num> items = [];

class C {
  static num count = 0;
}

void first() {}

String? r3;
String state() => r3 ??= 'v3 ${[
      [run('back'), back, t(() => ++back), run('back')],
      [run('three'), three, t(() => ++three), run('three')],
      [split, run('split++'), split],
      [given, run('given')],
    ].join(' ')}';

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
