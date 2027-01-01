// The variables of a pattern with || captured by functions and written.
Object? make(int k) => [(1, 10, 'a'), (2, 20, 'b'), (3, 30, 'c'), (4, 40, 'd')][k];

String statement(Object? v) {
  switch (v) {
    case (1, int x, String s) || (2, int x, String s) || (3, int x, String s):
      int read() => x;
      final write = (int n) => x = n;
      void direct() {
        x += 1;
      }

      final before = x;
      x = x + 2;
      direct();
      final seen = read();
      write(seen * 2);
      s += '!';
      return '$before $seen $x ${read()} $s ${(() => s)()}';
    default:
      return 'none';
  }
}

String shared(Object? v) {
  switch (v) {
    case (1, int x, _) || (2, int x, _):
    case (3, int x, _):
      final read = () => x;
      x += 1;
      return '$x ${read()}';
    case _:
      return 'other';
  }
}

List<int Function()> ifCase(List<Object?> values) {
  final result = <int Function()>[];
  for (final v in values) {
    if (v case (1, int x, _) || (_, int x, _) when x > 10 || x == 10) {
      result.add(() => x++);
      x += 5;
    }
  }
  return result;
}

int expression(Object? v) => switch (v) {
      (1, int x, _) || (2, int x, _) => (() => x)() + x,
      _ => -1,
    };

Iterable<int> generator(Object? v) sync* {
  if (v case [int x, 1] || [int x, 2]) {
    final next = () => ++x;
    yield next();
    yield next();
    yield x;
  }
}

Future<int> later(Object? v) async {
  switch (v) {
    case (1, int x, _) || (2, int x, _):
      final add = () => x += 1;
      await null;
      add();
      await null;
      return add() + x;
  }
  return 0;
}

double number(Object? v) {
  if (v case {'a': double d} || {'b': double d}) {
    final half = () => d /= 2;
    half();
    half();
    return d;
  }
  return 0.5;
}

/// The first side declares its variable and then fails.
String late(Object? v) {
  if (v case (int x, 'z', _) || (_, int x, _)) {
    final read = () => x;
    x *= 3;
    return '${read()}';
  }
  return 'none';
}

Future<void> main() async {
  for (var k = 0; k < 4; k++) {
    final v = make(k);
    print('${statement(v)} / ${shared(v)} / ${expression(v)} / ${late(v)} / ${await later(v)}');
  }
  final functions = ifCase([make(0), make(1), make(2)]);
  print([for (final f in functions) f(), for (final f in functions) f()]);
  print([...generator([1, 1]), ...generator([5, 2]), ...generator([1, 3])]);
  print([number({'a': 10.0}), number({'b': 3.0}), number({})]);
  onlyDirect();
}

/// The function that writes the variable never leaves this one.
void onlyDirect() {
  Object v = (2, 20);
  if (v case (1, int x) || (2, int x)) {
    void increment() {
      x++;
    }

    increment();
    print(x);
  }
  (int, int) w = (1, 10);
  switch (w) {
    case (1, int x) || (2, int x):
      void inc() {
        x++;
      }
      inc();
      print(x);
  }
  final list = [
    if (v case (1, int y) || (2, int y)) ...[
      () => y++,
      () => y,
    ],
  ];
  print([for (final f in list) f()]);
}
