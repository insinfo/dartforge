import 'dart:async';

/// The value of a `late` field, or that nothing wrote it.
String at(Object? Function() read) {
  try {
    return '${read()}';
  } on Error {
    return 'unset';
  }
}

class Pair {
  late int c;
  late int a;
  late String b;
}

class Base {
  late int m;
}

class Sub extends Base {
  late int s;
}

class Loss {
  late int b;
  late int a;
}

final pairs = <Pair>[];
final subs = <Sub>[];
final losses = <Loss>[];

void fill() {
  pairs.add(Pair()
    ..a = 1
    ..b = 'two');
  pairs.add(Pair()..a = 3);
  pairs.add(Pair()..b = 'four');
  subs.add(Sub()..s = 5);
  losses.add(Loss()..a = 6..b = 7);
}

String shown() => [
      for (final p in pairs) '${at(() => p.a)} ${at(() => p.b)}',
      for (final s in subs) '${at(() => s.m)} ${at(() => s.s)}',
      for (final l in losses) '${at(() => l.a)} ${at(() => l.b)}',
    ].join(' | ');

void main() {
  print('main');
  fill();
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v3 ${shown()}');
