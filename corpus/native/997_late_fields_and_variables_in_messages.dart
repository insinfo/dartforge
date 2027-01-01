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

// Fields at and after the 62nd, which the heap does not tell apart by class.
class Wide {
  late int first;
  int f0 = 0,
      f1 = 1,
      f2 = 2,
      f3 = 3,
      f4 = 4,
      f5 = 5,
      f6 = 6,
      f7 = 7,
      f8 = 8,
      f9 = 9,
      f10 = 10,
      f11 = 11,
      f12 = 12,
      f13 = 13,
      f14 = 14,
      f15 = 15,
      f16 = 16,
      f17 = 17,
      f18 = 18,
      f19 = 19,
      f20 = 20,
      f21 = 21,
      f22 = 22,
      f23 = 23,
      f24 = 24,
      f25 = 25,
      f26 = 26,
      f27 = 27,
      f28 = 28,
      f29 = 29,
      f30 = 30,
      f31 = 31,
      f32 = 32,
      f33 = 33,
      f34 = 34,
      f35 = 35,
      f36 = 36,
      f37 = 37,
      f38 = 38,
      f39 = 39,
      f40 = 40,
      f41 = 41,
      f42 = 42,
      f43 = 43,
      f44 = 44,
      f45 = 45,
      f46 = 46,
      f47 = 47,
      f48 = 48,
      f49 = 49,
      f50 = 50,
      f51 = 51,
      f52 = 52,
      f53 = 53,
      f54 = 54,
      f55 = 55,
      f56 = 56,
      f57 = 57,
      f58 = 58,
      f59 = 59,
      f60 = 60,
      f61 = 61,
      f62 = 62,
      f63 = 63;
  late int near;
  late int? far;
  late int never;
}

// A key of a map that reads a `late` field for its hash.
class Key {
  late int id;
  @override
  int get hashCode => id;
  @override
  bool operator ==(Object other) => other is Key && other.id == id;
}

String read(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return '$e';
  }
}

void show(String name, Box x) => print('$name: ${[
      read(() => x.a),
      read(() => x.b),
      read(() => x.c),
      read(() => x.d),
      read(() => x.e)
    ]}');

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

Future<void> wide() async {
  final x = Wide()
    ..first = 1
    ..near = 2
    ..far = null;
  final port = ReceivePort()..sendPort.send([x, Wide()]);
  for (final y in (await port.first as List<Object>).cast<Wide>()) {
    print('wide: ${[
      read(() => y.first),
      y.f0,
      y.f63,
      read(() => y.near),
      read(() => y.far),
      read(() => y.never)
    ]}');
  }
}

Future<void> keys() async {
  final key = Key()..id = 7;
  final map = {key: 'seven', Key()..id = 8: 'eight'};
  final port = ReceivePort()..sendPort.send((map, key, map.keys.toSet()));
  final (copy, own, set) =
      await port.first as (Map<Key, String>, Key, Set<Key>);
  print(
      'keys: ${copy[own]} ${copy[Key()..id = 8]} ${set.contains(own)} ${copy.length}');
}

// Written after the closure left: the copy has its own variable, still without a value.
Future<void> writtenAfter() async {
  late int later;
  final port = ReceivePort()..sendPort.send(() => read(() => later));
  later = 5;
  final copy = await port.first as String Function();
  print('after: ${copy()} $later');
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
  await wide();
  await keys();
  await writtenAfter();
}
