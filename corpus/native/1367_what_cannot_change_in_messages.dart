// What cannot change is one object in all the isolates of a program: `identical` holds after a
// message, in any number of isolates, and an identity table finds it (N393).
import 'dart:ffi';
import 'dart:io';
import 'dart:isolate';
import 'dart:typed_data';

@pragma('vm:deeply-immutable')
final class Deep {
  Deep(this.n, this.text);
  final int n;
  final String text;
}

enum Color { red }

class K {
  const K(this.v);
  final Object? v;
}

class Box<T> {
  Box(this.value);
  final T value;
  bool holds(Object? other) => other is T;
  T cast(Object? other) => other as T;
}

int top(int x) => x;
T same<T>(T x) => x;

/// Answers with what came, and sends it on through another isolate first.
void echo((SendPort, int) message) {
  final (ready, more) = message;
  final port = ReceivePort();
  ready.send(port.sendPort);
  Future<SendPort>? next;
  port.listen((m) async {
    final (SendPort answer, Object? value) = m as (SendPort, Object?);
    if (more == 0) {
      answer.send([value, value, [value]]);
      return;
    }
    next ??= () async {
      final ready = ReceivePort();
      await Isolate.spawn(echo, (ready.sendPort, more - 1));
      return await ready.first as SendPort;
    }();
    final back = ReceivePort();
    (await next!).send((back.sendPort, value));
    final [a, _, _] = await back.first as List;
    answer.send([a, value, [a]]);
  });
}

Future<List> sent(SendPort to, Object? value) async {
  final answer = ReceivePort();
  to.send((answer.sendPort, value));
  return await answer.first as List;
}

Future<void> main(List<String> args) async {
  final n = args.length;
  final ready = ReceivePort();
  await Isolate.spawn(echo, (ready.sendPort, 1));
  final to = await ready.first as SendPort;
  final text = 'x' * (n + 3);
  final values = <String, Object>{
    'made string': text,
    'two byte string': '\u0101' * (n + 3),
    'one char': 'abc'[n],
    'made char': String.fromCharCodes([n + 97]),
    'empty': 'abc'.substring(n + 3),
    'literal': 'literal',
    'int as string': '${n + 12345}',
    'big int': (1 << 62) + n,
    'double': n + 1.5,
    'simd': Float32x4(1, 2, 3, 4.0 + n),
    'simd int': Int32x4(1, 2, 3, 4 + n),
    'simd double': Float64x2(1, 2.0 + n),
    'regexp': RegExp('a$n'),
    'trace': StackTrace.current,
    'send port': to,
    'capability': Capability(),
    'pointer': Pointer<Int8>.fromAddress(n + 8),
    'deep': Deep(n, text),
    'enum': Color.red,
    'const': const K(1),
    'top': top,
    'instantiated': same<int>,
    'closure': () => 1,
    'type': List<int>,
    'type made': <List<int>>[].runtimeType,
    'bool': n == 0,
    'plain': K(n),
    'list': [n],
  };
  for (final MapEntry(:key, :value) in values.entries) {
    final [a, b, [c]] = await sent(to, value);
    final [d, _, _] = await sent(to, value);
    final map = Map<Object, int>.identity()..[value] = 1;
    final r = await Isolate.run(() => value);
    final table = await Isolate.run(() => Map<Object, int>.identity()..[value] = 2);
    print('$key: ${identical(a, b)} ${identical(a, c)} ${identical(a, value)} ${identical(a, d)} '
        '${map[a]} ${identical(r, value)} ${table[value]} '
        '${identityHashCode(a) == identityHashCode(value)} ${a == value}');
  }

  // Two strings with the same units are two objects, there and here.
  final pair = ['y' * (n + 2), 'y' * (n + 2)];
  final [p as List, _, _] = await sent(to, pair);
  print([identical(pair[0], pair[1]), for (final x in p) for (final y in pair) identical(x, y)]);
  print([p[0] == p[1], p[0].hashCode == pair[1].hashCode, '${p[0]}${p[1]}']);

  // What came from another isolate is still a `String`.
  final [s, _, _] = await sent(to, text);
  final box = Box<String>(s as String);
  print([s.runtimeType, box.holds(s), box.cast(s), Box<int>(1).holds(s), Box<Comparable<String>>(s).holds(text)]);
  print([same<Object>(s) is String, <String>[s].contains(text), <Object>{s, text}.length, {s: 1}[text]]);
  print([(Set<Object>.identity()..addAll([s, text, ...pair, ...p])).length, s.toUpperCase(), '$s$text'.length]);

  // Many of them, while others die.
  final kept = <Object>[], marks = Set<Object>.identity();
  for (var i = 0; i < 300; i++) {
    final text = 'text $i', deep = Deep(i, text);
    if (i % 10 == 0) {
      kept.addAll([text, deep]);
      marks.addAll([text, deep]);
    }
    final [a as List, _, _] = await sent(to, [text, deep, RegExp(text), List.filled(200, i)]);
    if (!identical(a[0], text) || !identical(a[1], deep) || !identical((a[1] as Deep).text, text)) {
      print('another object: $i');
    }
  }
  final [back as List, _, _] = await sent(to, kept);
  print([kept.length, [for (final x in back) if (marks.contains(x)) x].length, back.whereType<Deep>().last.n]);
  exit(0);
}
