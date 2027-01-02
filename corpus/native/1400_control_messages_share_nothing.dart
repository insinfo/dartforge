// A control message leaves the isolate group, so what the isolates share by an ordinary
// message (ports, capabilities, strings, vectors) is another object where it arrives. The
// constants and the types are the same.
import 'dart:async';
import 'dart:isolate';
import 'dart:typed_data';

Future<void> main() async {
  final ports = ReceivePort();
  final received = StreamIterator(ports);
  Future<Object?> next() async {
    await received.moveNext();
    return received.current;
  }

  Future<Object?> ping(Object? response) {
    Isolate.current.ping(ports.sendPort, response: response);
    return next();
  }

  Future<Object?> sent(Object? message) {
    ports.sendPort.send(message);
    return next();
  }

  final n = int.parse('3');
  final text = 'x$n', capability = Capability(), sendPort = ports.sendPort, type = <List<int>>[].runtimeType;
  final values = <String, Object?>{
    'text': text,
    'two bytes': 'x$n\u0100',
    'long': 'abc' * (100 * n),
    'part': 'hello'.substring(n),
    'of a code': String.fromCharCode(0x61 + n),
    'empty': '',
    'literal': 'abc',
    'capability': capability,
    'send port': sendPort,
    'type': type,
    'constant': const [1],
    'large': (1 << 62) + n,
    'double': n + 0.5,
    'four floats': Float32x4(1, 2, 3, n + 0.0),
    'four integers': Int32x4(1, 2, 3, n),
    'two doubles': Float64x2(1, n + 0.0),
    'list': [n],
    'bytes': Uint8List(n),
  };
  for (final MapEntry(:key, :value) in values.entries) {
    final hash = identityHashCode(value);
    final one = await ping(value), other = await ping(value);
    final list = await ping([value, value]) as List;
    print('$key: ${identical(one, value)} ${identical(one, other)} ${identical(list[0], value)} '
        '${identical(list[0], list[1])} ${identical(await ping(one), one)} ${hash == identityHashCode(one)}');
  }
  print('${await ping(capability) == capability} ${await ping(sendPort) == sendPort} ${await ping(text) == text}');

  // An ordinary message brings the same object, before and after a control message.
  for (final value in [text, capability, sendPort]) {
    final answer = await ping(value);
    print('${identical(await sent(value), value)} ${identical(answer, value)} '
        '${identical(await sent(answer), answer)} ${identical(await sent(answer), value)}');
  }

  // Tables whose keys are other objects now.
  final [map as Map, set as Set, key, ...] = await ping([
    {capability: 1, sendPort: 2, text: 3, type: 4, 'abc': 5},
    {capability, sendPort, text},
    capability,
  ]) as List;
  print('${[capability, sendPort, text, type, 'abc', key].map((k) => map[k]).toList()} '
      '${[capability, sendPort, text].map(set.contains).toList()} '
      '${identical(map.keys.first, key)} ${identical(set.first, key)}');

  // Of another isolate, and the answer of an isolate that ends.
  await Isolate.spawn(back, (sendPort, capability));
  final returned = await next() as Object;
  final answer = await ping(returned);
  print('${identical(returned, capability)} ${identical(answer, capability)} ${answer == capability}');
  for (final value in [capability, text, const [1]]) {
    final isolate = await Isolate.spawn(nothing, null, paused: true);
    isolate.addOnExitListener(sendPort, response: value);
    isolate.resume(isolate.pauseCapability!);
    final answer = await next();
    print('${identical(answer, value)} ${answer == value}');
  }
  ports.close();
}

void back((SendPort, Capability) message) => message.$1.send(message.$2);

void nothing(void _) {}
