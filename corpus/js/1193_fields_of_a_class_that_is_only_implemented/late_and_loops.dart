// A trusted `late` field, a loop and a pattern.
final log = <String>[];

final class Late {
  @pragma('dart2js:late:trust')
  late int ready;
}

abstract final class ReadsLate implements Late {
  int twice() => ready + this.ready;
}

final class Mine extends ReadsLate {
  @override
  int get ready {
    log.add('ready');
    return 21;
  }

  @override
  set ready(int v) => log.add('set $v');
}

class Box {
  final int held;
  Box(this.held);
}

abstract class Base implements Box {
  int get square => held * held;
  int pick(int a, int b) => a - b;
  int run() => pick(held, held);
  bool get same => held == held;
}

class Counter extends Base {
  int n = 0;
  @override
  int get held => ++n;
}

int after(int a, int b) => b * 10 + a;

int next() {
  log.add('next');
  return 1;
}

abstract class Order implements Box {
  int run() => after(held, next());
}

class Loud extends Order {
  @override
  int get held {
    log.add('held');
    return 2;
  }
}

abstract class Loop implements Box {
  int run() {
    var s = 0;
    for (var i = 0; i < held; i++) {
      s += held;
    }
    return s;
  }
}

class Shrinks extends Loop {
  int n = 6;
  @override
  int get held => --n;
}

abstract class Case implements Box {
  String run() => switch (this) {
        Box(held: 1) => 'one',
        Box(held: 2) => 'two',
        Box(held: var x) => 'other $x',
      };
}

class Steps extends Case {
  int n;
  Steps(this.n);
  @override
  int get held => ++n;
}

void run() {
  print('${Mine().twice()} $log');
  log.clear();
  final c = Counter();
  print('${c.square} ${c.run()} ${c.same} ${c.n}');
  print('${Loud().run()} $log');
  print(Shrinks().run());
  for (var i = 0; i < 3; i++) {
    final s = Steps(i);
    print('${s.run()} ${s.n}');
  }
}
