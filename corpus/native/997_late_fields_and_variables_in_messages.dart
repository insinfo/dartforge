// A `late` field or captured variable that was written is written in the copy a
// message makes, and one that was not still throws.
import 'dart:isolate';

class Lazy {
  Lazy(this.base);
  final int base;
  static int runs = 0;
  late final int? twice = compute();
  late int next = base + 1;
  int? compute() {
    runs++;
    return base < 0 ? null : base * 2;
  }
}

class Node {
  Node(this.id);
  final int id;
  late Node next;
  late int value;
}

class Box {
  late int a;
  late final String b;
  late int? c;
  late double d;
  late int e;
}

String read(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return '$e';
  }
}

void show(String name, Box x) => print('$name: ${[read(() => x.a), read(() => x.b), read(() => x.c), read(() => x.d), read(() => x.e)]}');

Box make() => Box()
  ..a = 1
  ..b = 'b'
  ..c = null
  ..d = 1.5;

void entry(SendPort port) => Isolate.exit(port, make());
void argument(List<Object> l) {
  show('argument', l[0] as Box);
  (l[1] as SendPort).send(1);
}

// Few objects in the message and thousands of other written fields in the heap.
Future<void> amongMany() async {
  final others = [for (var i = 0; i < 5000; i++) Node(i)..value = i];
  late int written;
  late int? empty;
  late double number;
  late int never;
  written = 7;
  empty = null;
  number = 2.5;
  final ran = Lazy(-1)..twice;
  final text = await Isolate.run(() {
    final before = Lazy.runs;
    return '$written $empty $number ${read(() => never)} ${ran.twice} ${Lazy.runs - before}';
  });
  print(text);
  never = others.where((n) => n.value == n.id).length;
  print(never);
}

Future<void> variables() async {
  late int a;
  late String b;
  late final int? c;
  late double d;
  late int e;
  a = 1;
  b = 'b';
  c = null;
  d = 2.5;
  final list = await Isolate.run(() {
    String e1;
    try {
      e1 = '$e';
    } catch (x) {
      e1 = '$x';
    }
    return '$a $b $c $d $e1';
  });
  print(list);
  e = 1;
  print(e);
}

Future<void> main() async {
  show('here', make());
  var port = ReceivePort()..sendPort.send(make());
  show('send', await port.first as Box);
  port = ReceivePort();
  await Isolate.spawn(entry, port.sendPort);
  show('exit', await port.first as Box);
  show('run', await Isolate.run(make));
  port = ReceivePort();
  await Isolate.spawn(argument, [make(), port.sendPort]);
  await port.first;

  // An initializer that already ran does not run again in the copy.
  final ran = Lazy(-1)..twice, waits = Lazy(3);
  ran.next = 0;
  final text = await Isolate.run(() {
    final before = Lazy.runs;
    return '${ran.twice} ${ran.next} ${Lazy.runs - before} ${waits.twice} ${waits.next} ${Lazy.runs - before}';
  });
  print(text);

  // Cycles, and only some of the objects with the field written.
  final nodes = [for (var i = 0; i < 2000; i++) Node(i)];
  for (final n in nodes) {
    n.next = nodes[(n.id + 1) % nodes.length];
    if (n.id.isEven) n.value = 0;
  }
  final copy = await Isolate.run(() => nodes);
  var written = 0, wrong = 0;
  for (final n in copy) {
    if (!identical(n.next, copy[(n.id + 1) % copy.length])) wrong++;
    if (read(() => n.value) == '0') written++;
  }
  print('$written $wrong');
  await variables();
  await amongMany();
}
