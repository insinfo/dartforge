import 'dart:async';
import 'dart:collection';
import 'dart:convert';
import 'dart:math';
import 'dart:typed_data';

// Uses much of the runtime, so that the output has most of its names. The test
// appends classes whose members have those names, and calls `work` in the middle.
Future<void> work() async {
  final l = [3, 1, 2]..sort();
  print(l.every((x) => x > 0));
  print(l.map((x) => x * 2).toList());
  print(l.fold<int>(0, (a, b) => a + b));
  print(jsonEncode({'a': 1, 'b': [1, 2]}));
  print(jsonDecode('{"x":[1,2.5,null,true],"types":{"y":1}}'));
  print('a-b-c'.split('-')..removeAt(0));
  print('abc'.replaceAllMapped(RegExp('[ab](?<n>c?)'), (x) => '<${x[0]}>'));
  final s = <Object?>{1, 'a', null, 2.5, const Duration(seconds: 3)};
  print('${s.length} ${s.contains('a')}');
  print(DateTime.utc(2020, 1, 2, 3, 4, 5, 6).toIso8601String());
  print(Uri.parse('http://a.b/c?d=e').queryParameters);
  try {
    (1 as dynamic).nothing();
  } on NoSuchMethodError {
    print('no such method');
  }
  try {
    throw FormatException('x', 'yz', 1);
  } catch (e, t) {
    print('$e ${t is StackTrace}');
  }
  await Future<void>.delayed(Duration.zero);
  final odd = Stream.fromIterable([1, 2, 3]).where((x) => x.isOdd);
  print(await odd.toList());
  print(BigInt.from(3).pow(50));
  print(Uint8List.fromList([1, 2, 300]));
  print(identical(const [1], const [1]));
  print((1, a: 2));
  print(#x);
  print(Queue<int>()
    ..add(1)
    ..addFirst(2));
  print(sqrt(2).toStringAsFixed(3));
  print(StringBuffer()
    ..write('a')
    ..writeAll([1, 2]));
  print(Function.apply((a, {b}) => '$a$b', [1], {#b: 2}));
  Timer.run(() => print('timer'));
  await Future<void>.delayed(const Duration(milliseconds: 5));
}
