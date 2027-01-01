// What `dart:core` and `dart:async` gained after 3.6, on every target.
import 'dart:async';

class Countdown implements Iterator<int> {
  Countdown(this._next);
  int _next;
  @override
  int get current => _next + 1;
  @override
  bool moveNext() => _next-- > 0;
}

String attempt(Object? Function() body) {
  try {
    return '${body()}';
  } on FormatException catch (e) {
    return 'FormatException ${e.offset}';
  } on RangeError catch (e) {
    return 'RangeError ${e.name}';
  } on UnsupportedError {
    return 'UnsupportedError';
  }
}

Future<void> main() async {
  var made = 0;
  final down = Iterable<int>.withIterator(() {
    made++;
    return Countdown(4);
  });
  print([down.toList(), down.length, down.map((i) => i * i).last, made]);
  print([down is Iterable<Object>, down.where((i) => i.isOdd).toList()]);

  final source = [3, 1, 2];
  final fixed = List<num>.unmodifiableOf(source);
  source[0] = 9;
  print([fixed, fixed is List<num>, fixed is List<int>]);
  print(attempt(() => fixed[0] = 1));
  print(attempt(() => fixed.add(1)));
  final map = {'a': 1};
  final frozen = Map<String, num>.unmodifiableOf(map);
  map['b'] = 2;
  print([frozen, attempt(() => frozen['c'] = 3)]);

  print([
    for (final n in [1, 2, 12, 0x40000000, 0x80000000, -1, -8])
      [n.trailingZeroBitCount, n == -1 || n == -8 ? 0 : n.oneBitCount],
  ]);

  print(Uri.parseIPv4Address('127.0.0.1'));
  print(Uri.parseIPv4Address('at 10.20.30.40;', 3, 14));
  for (final text in ['1.2.3', '1.2.3.256', '01.2.3.4', '1.2.3.4.5', '']) {
    print(attempt(() => Uri.parseIPv4Address(text)));
  }
  print(attempt(() => Uri.parseIPv4Address('1.2.3.4', 2, 99)));

  final now = Future<Object>.syncValue('value');
  final order = <Object>[];
  final waiting = now.then(order.add);
  scheduleMicrotask(() => order.add('microtask'));
  await waiting;
  await null;
  print([order, now is Future<String>]);
  final paused = Future.pause(const Duration(milliseconds: 250))
      .then((_) => order.add('pause'));
  await Future.pause();
  order.add('zero');
  await paused;
  print(order);
}
