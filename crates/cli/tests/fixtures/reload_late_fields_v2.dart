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
  late String b;
  late int a;
}

class Base {
  late int n = 10;
  late int m;
}

class Sub extends Base {
  late int s;
}

class Loss {
  late int b;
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
  losses.add(Loss()..b = 7);
}

String shown() => [
      for (final p in pairs) '${at(() => p.a)} ${at(() => p.b)}',
      for (final s in subs) '${at(() => s.n)} ${at(() => s.m)} ${at(() => s.s)}',
      for (final l in losses) '${at(() => l.b)}',
    ].join(' | ');

void main() {
  print('main');
  fill();
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v2 ${shown()}');
