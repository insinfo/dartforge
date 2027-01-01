import 'dart:async';
import 'dart:isolate';

/// Live records of every kind of place: a static, a set, a constant, a closure,
/// another isolate, and one whose shape leaves the program for a while.
final point = (x: 1, y: 'two');
final Set<Object> seen = {point, (0, name: 'zero')};
const Object fixed = Tag((label: 'l', size: 3));
final Object tag = fixed;
final Object held = hold();
final Object Function() capture = captured((c: 5, d: [6]));
final Object mine = (w: 'w', z: 2);
String other = '';

class Tag {
  final Object? value;
  const Tag(this.value);
}

Object Function() captured(({int c, List<int> d}) record) =>
    () => (record, sum: record.c + record.d.first);

Object hold() => (m: 1, n: 'n');

void main() async {
  print('main');
  final port = ReceivePort()..listen((text) => other = '$text');
  await Isolate.spawn(work, port.sendPort);
  Timer.periodic(Duration(milliseconds: 25), (t) => tick());
}

void work(SendPort port) =>
    Timer.periodic(Duration(milliseconds: 25), (t) => port.send(remote()));

String remote() =>
    'v1 $mine ${mine is ({String w, int z})} ${mine == (w: 'w', z: 2)}';

void tick() {
  if (!other.startsWith('v1')) return;
  final t = (tag as Tag).value;
  print('v1 $point ${point.y} ${seen.contains((x: 1, y: 'two'))} $seen '
      '| $t ${t == (label: 'l', size: 3)} ${identical(tag, fixed)} '
      '| $held ${held is ({int m, String n})} | ${capture()} | $other');
}
