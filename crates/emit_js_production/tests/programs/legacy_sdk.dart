// The parts of the SDK whose implementation is JavaScript of its own.
import 'dart:async';
import 'dart:collection';
import 'dart:convert';
import 'dart:math';
import 'dart:typed_data';

Stream<int> count(int n) async* {
  for (var i = 0; i < n; i++) {
    await Future<void>.delayed(Duration.zero);
    yield i;
  }
}

Iterable<int> squares(int n) sync* {
  for (var i = 0; i < n; i++) {
    yield i * i;
  }
}

Future<void> main() async {
  print(BigInt.parse('123456789012345678901234567890') * BigInt.from(-3));
  print(BigInt.two.modPow(BigInt.from(100), BigInt.from(1000007)));
  print(RegExp(r'a.c', dotAll: true).hasMatch('a\nc'));
  print(RegExp(r'(?<=a)b').firstMatch('ab')?.start);
  final named = RegExp(r'(?<year>\d+)-(?<month>\d+)').firstMatch('2026-12')!;
  print([named.namedGroup('year'), named.groupNames.toList()]);
  print(RegExp(r'\p{L}+', unicode: true).stringMatch('12 \u00e9t\u00e9'));
  print('a.b.c'.replaceAll('.', '-').replaceAllMapped('b', (m) => '<${m[0]}>'));
  print(await count(3).map((i) => i * 2).toList());
  print(squares(4).toList());
  final done = <String>[];
  scheduleMicrotask(() => done.add('microtask'));
  await Future.wait([Future.value(1), Future.delayed(Duration.zero, () => 2)]);
  print(done);
  final bytes = Uint8List.fromList(utf8.encode('\u00e9\u2028 text'));
  print([bytes, utf8.decode(bytes).length, base64Encode(bytes)]);
  print(ByteData.sublistView(bytes).getUint16(0));
  // No integral double: JavaScript prints it without `.0`.
  print(Float64List.fromList([0.5, 1.25, -2.75]).map((x) => x * 3).toList());
  print(jsonDecode('{"a": [1, 2.5, null, true, "x"], "b": {}}'));
  print(jsonEncode({
    'k': [1, null, '\u2028']
  }));
  print(SplayTreeMap.of({3: 'c', 1: 'a'})..putIfAbsent(2, () => 'b'));
  print(pow(2, 10));
  print(DateTime.utc(2026, 12, 24).toIso8601String());
  print(Object.hash(1, 2) == Object.hash(1, 2));
  print(('record', x: 1).x);
  try {
    await count(1).firstWhere((i) => i > 5);
  } on StateError {
    print('no element');
  }
  await runZonedGuarded(() async => throw StateError('zone'), (e, s) {
    print('caught $e');
  });
}
