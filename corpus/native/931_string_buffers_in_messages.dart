// A `StringBuffer` sent in a message is a copy, also when the message goes to
// the isolate that sends it: what one of them writes later never shows in the
// other (N229).
import 'dart:isolate';

class Lines extends StringBuffer {
  Lines(this.name) : super('<');
  final String name;
  int count = 0;

  void line(String text) {
    count++;
    writeln('$count $text');
  }
}

class Upper implements StringBuffer {
  Upper(this.inner);
  final StringBuffer inner;
  @override
  void write(Object? o) => inner.write('$o'.toUpperCase());
  @override
  String toString() => inner.toString();
  @override
  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
}

Future<T> send<T>(T value, void Function() afterwards) async {
  final port = ReceivePort();
  port.sendPort.send(value);
  afterwards();
  return await port.first as T;
}

void other(List<Object?> message) {
  final buffer = message[1] as StringBuffer;
  final before = '$buffer';
  buffer.write('-other');
  (message[0] as SendPort).send([before, '$buffer', buffer]);
  buffer.write('-late');
}

Future<void> main() async {
  final a = StringBuffer('ab');
  final b = await send(a, () => a.write('cd'));
  b.write('XY');
  print('$a $b ${identical(a, b)}');

  // Sent again after it arrived, and the copy of the copy.
  final c = await send(b, () => b.write('12'));
  c.write('zw');
  final d = await send(c, () => c.writeCharCode(0x21));
  d.writeCharCode(0x3F);
  print('$a $b $c $d');

  // Units above 0xFF, one that widens the buffer later, and a surrogate pair.
  final wide = StringBuffer('\u03B1\u03B2');
  final wide2 = await send(wide, () => wide.writeCharCode(0x1F600));
  wide2.writeCharCode(0x3B3);
  print('$wide $wide2 ${wide.length} ${wide2.length}');
  final narrow = StringBuffer('n');
  final narrow2 = await send(narrow, () => narrow.write('\u0416'));
  narrow2.write('o');
  print('$narrow $narrow2');

  // Empty, cleared, and longer than the first capacity.
  final empty = StringBuffer();
  final empty2 = await send(empty, () => empty.write('later'));
  empty2.write('copy');
  print('$empty $empty2');
  final cleared = StringBuffer('gone')..clear();
  final cleared2 = await send(cleared, () => cleared.write('x'));
  print('$cleared ${cleared2.isEmpty} ${cleared2.length}');
  final long = StringBuffer('0123456789' * 20);
  final long2 = await send(long, () {
    for (var i = 0; i < 40; i++) {
      long.write('*');
    }
  });
  for (var i = 0; i < 40; i++) {
    long2.write('+');
  }
  print('$long');
  print('$long2');

  // Inside collections and objects, twice in one message, and in a closure.
  final shared = StringBuffer('s');
  final list = await send<List<Object?>>(
      [shared, {'k': shared}, 'text'], () => shared.write('1'));
  final first = list[0] as StringBuffer;
  first.write('2');
  print('$shared $list ${identical(first, (list[1] as Map)['k'])}');
  String read([String more = '']) {
    shared.write(more);
    return '$shared';
  }

  final read2 = await send(read, () => read('3'));
  print('${read2('4')} ${read()}');

  // A subclass has fields of its own; a class that only implements it does not
  // have a buffer, and the one it holds is copied.
  final name = 'name of ${a.length}';
  final lines = Lines(name)..line('one');
  final lines2 = await send(lines, () => lines.line('two'));
  lines2.line('deux');
  print('$lines|$lines2|${lines.count} ${lines2.count} ${lines2.name}');
  final upper = Upper(StringBuffer('u'));
  final upper2 = await send(upper, () => upper.write('pper'));
  upper2.write('x');
  print('$upper $upper2');

  // A string is a value: the copy is the same text.
  final text = await send('v$a', () => a.write('!'));
  print('$text $a');

  // Another isolate.
  final port = ReceivePort();
  final far = StringBuffer('far');
  await Isolate.spawn(other, [port.sendPort, far]);
  far.write('-main');
  final answer = await port.first as List<Object?>;
  (answer[2] as StringBuffer).write('-back');
  print('$far $answer');
}
