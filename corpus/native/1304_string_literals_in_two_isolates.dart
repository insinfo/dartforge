// A string literal is the same object in two isolates.
import 'dart:isolate';

const named = 'named \u0101';

List<Object> literals() => ['a', 'abc', 'two bytes \u0101', 'adjacent ' 'parts', named, 'of $named', ''];

Object same(List<Object?> a, List<Object?> b) => [for (var i = 0; i < a.length; i++) identical(a[i], b[i])];

Future<void> main() async {
  final mine = literals();
  print(same(mine, await Isolate.run(() => mine)));
  print(same(mine, await Isolate.run(literals)));
  print(await Isolate.run(() => same(mine, literals())));

  // In the keys of a map by identity and in a response of the isolate itself.
  final map = await Isolate.run(() => Map<Object, int>.identity()
    ..['abc'] = 1
    ..['two bytes \u0101'] = 2);
  print([map['abc'], map['two bytes \u0101'], map['ab${'c'.toLowerCase()}']]);
  final port = ReceivePort();
  final answers = port.asBroadcastStream();
  for (final text in ['abc', 'two bytes \u0101']) {
    final answer = answers.first;
    Isolate.current.ping(port.sendPort, response: text);
    print(identical(await answer, text));
  }
  port.close();
}
