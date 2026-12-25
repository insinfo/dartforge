// ddc-wrong: UP74, dartdevc 3.6.2 keeps one `late` local for all the iterations of a loop in an `async` function, so the first line prints `10 10` (and every later line that reads an older closure is wrong too); dartdevc 3.14.5, the VM and dart2js give each iteration its own variable.
// A `late` local declared in the body of a loop is a new variable at each
// iteration, also in `async` and `async*` functions and across an `await`:
// a closure keeps the variable of its own iteration, and its initializer
// runs at the first read of that variable.
Future<int> later(int v) async => v;

Future<void> main() async {
  final plain = <int Function()>[];
  for (var i = 0; i < 2; i++) {
    late int g = i * 10;
    plain.add(() => g);
  }
  print('${plain[1]()} ${plain[0]()}');

  // `late final`, written once in each iteration after an `await`.
  final written = <int Function()>[];
  for (final v in [3, 4]) {
    late final int w;
    written.add(() => w);
    w = await later(v);
  }
  print(written.map((f) => f()).toList());

  // The initializer runs once per variable, at the first read.
  final log = <String>[];
  final lazy = <int Function()>[];
  var k = 0;
  while (k < 3) {
    final j = k;
    late int x = () {
      log.add('init $j');
      return j * j;
    }();
    lazy.add(() => x + x);
    k = await later(k + 1);
  }
  log.add('loop done');
  print('${lazy[2]()} ${lazy[0]()} ${lazy[2]()} $log');

  // A `switch` expression initializer that reads the variable of another
  // iteration before it ends.
  final chained = <int Function()>[];
  for (var i = 0; i < 3; i++) {
    late int g = switch (i) {
      0 => 1,
      int n => chained[n - 1]() * 10 + n,
    };
    chained.add(() => g);
    await later(i);
  }
  print('${chained[2]()} ${chained[0]()} ${chained[1]()}');

  // An `async*` body.
  print(await stream(3).map((f) => f()).toList());
}

Stream<int Function()> stream(int count) async* {
  for (var i = 0; i < count; i++) {
    final v = await later(i + 100);
    late int y = v + 1;
    yield () => y;
  }
}
