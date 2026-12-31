// ddc-wrong: UP95, dartdevc 3.6.2 gives two parameters of one JavaScript function the same name in `int hidden<T>(int T)`, so its module does not load; dartdevc 3.14.5, the VM and dart2js are right.
// Locals and parameters named like the temporaries, helpers and aliases of the
// generated JavaScript, in functions that need those: each function adds the
// ones that it declares. A test of the emitter makes the same program with every
// name that its output has (`locals_named_like_the_names_of_the_emitter`).
import 'dart:async';

class Box {
  int a = 0, b = 0;
  Box? next;
  int add(int x, {int by = 1}) => a += x * by;
  Box operator +(int x) => Box()..a = a + x;
  int operator [](int i) => b + i;
  void operator []=(int i, int v) => b = i * v;
}

T same<T>(T x) => x;

mixin Named {
  String get label => 'named';
}

class Item extends Box with Named {}

extension More<E> on Iterable<E> {
  bool holds<F>(Object? x, {int skipped = 0}) => x is E && x is F;
}

Future<int> later(int x) async => x;

int plain<T extends Object>(int first, T? value,
    {int t$0 = 0,
    int t$2 = 2,
    int t$w0 = 4,
    int t$w2 = 6,
    int t$e0 = 8,
    int t$e2 = 10,
    int t$ex0 = 12,
    int t$ex2 = 14,
    int t$st0 = 16,
    int t$st2 = 18,
    int t$c0 = 20,
    int t$c2 = 22,
    int t$l0 = 24,
    int t$l2 = 26,
    int t$body = 28,
    int t$completer = 30,
    int t$err = 32,
    int t$it = 34,
    int t$res = 36,
    int t$m0 = 38,
    int t$R = 40,
    int t$P = 42,
    int t$G = 44,
    int t$Q = 46,
    int t$constRecord = 48,
    int t$constInstance = 50,
    int $this = 52,
    int $_get = 54,
    int $plus = 56,
    int $single = 58,
    int $indexed = 60,
    int opts = 62,
    int core = 64,
    int dart_rti = 66,
    int let = 74,
    int L$s0 = 76,
    int x$v0 = 78,
    int JSArray = 80}) {
  final t$1 = 1;
  final t$3 = 3;
  final t$w1 = 5;
  final t$w3 = 7;
  final t$e1 = 9;
  final t$e3 = 11;
  final t$ex1 = 13;
  final t$ex3 = 15;
  final t$st1 = 17;
  final t$st3 = 19;
  final t$c1 = 21;
  final t$c3 = 23;
  final t$l1 = 25;
  final t$l3 = 27;
  final t$code = 29;
  final t$controller = 31;
  final t$gen = 33;
  final t$r = 35;
  final t$self = 37;
  final T$0 = 39;
  final t$M = 41;
  final t$C = 43;
  final t$O = 45;
  final t$T0 = 47;
  final t$constTearOff = 49;
  final K1$0123456789ab = 51;
  final $add = 53;
  final $_set = 55;
  final $length = 57;
  final $map = 59;
  final args = 61;
  final self = 63;
  final dartx = 65;
  final _is = 67;
  final _as = 68;
  final _eval = 69;
  final _bind = 70;
  final _current = 71;
  final _datum = 72;
  final _yieldStar = 73;
  final arguments = 75;
  final x$s0 = 77;
  final Object$ = 79;

  var total = 0;
  final box = Box()
    ..a = 1
    ..add(2, by: 3)
    ..next = (Box()..a = 4);
  box.next?.a += 5;
  box.next?.next ??= Box()..b = 6;
  box[2] += 3;
  box[box.a++] ??= 1;
  final moved = box + 1;
  total += box.a + box.b + (box.next?.next?.b ?? 0) + moved.a;
  int Function(int) one = same;
  const generic = same;
  int Function(int) two = generic;
  total += one(1) + two(2);
  for (final (i, x) in [10, 20].indexed) {
    total += switch ([i, x]) {
      [0, int y] when y > 5 => y + i,
      [int y, ...final rest] => y + rest.length,
      _ => 0,
    };
  }
  for (var i = 0, j = 5; i < j; i++, j--) {
    final add = () => i + j;
    total += [
      1,
      if (i > 0) ...[2, 3],
      for (final k in [4]) k
    ].map((x) => x + add()).first;
  }
  outer:
  for (final x in [1, 2, 3]) {
    switch (x) {
      case 2:
        continue outer;
      case int y when y == 3:
        break outer;
      default:
        total += x;
    }
  }
  try {
    throw StateError('$first ${value ?? 'none'}');
  } on StateError catch (e, s) {
    total += e.message.length + (s is StackTrace ? 1 : 0);
  } finally {
    total++;
  }
  late final lazy = total + 1;
  var (p, q) = (lazy, 1);
  (p, q) = (q, p);
  final {'k': found, 'l': other} = {'k': p, 'l': q};
  int inner<S>(S x, {int named = 2, int? opt}) =>
      (opt ?? 0) + named + (x is T ? 1 : 0);
  total += found + other + inner<int>(1, opt: 3) + [7].single.bitLength;
  total += [1, 2].holds<T>(1) ? 1 : 0;
  dynamic wild = box;
  wild.a += 1;
  total += (wild.add(1, by: 2) as int) + (Item().label.length);
  final record = (total, name: value);
  final (n, name: same_) = record;
  return n +
      (same_ == value ? 1 : 0) +
      t$0 +
      t$1 +
      t$2 +
      t$3 +
      t$w0 +
      t$w1 +
      t$w2 +
      t$w3 +
      t$e0 +
      t$e1 +
      t$e2 +
      t$e3 +
      t$ex0 +
      t$ex1 +
      t$ex2 +
      t$ex3 +
      t$st0 +
      t$st1 +
      t$st2 +
      t$st3 +
      t$c0 +
      t$c1 +
      t$c2 +
      t$c3 +
      t$l0 +
      t$l1 +
      t$l2 +
      t$l3 +
      t$body +
      t$code +
      t$completer +
      t$controller +
      t$err +
      t$gen +
      t$it +
      t$r +
      t$res +
      t$self +
      t$m0 +
      T$0 +
      t$R +
      t$M +
      t$P +
      t$C +
      t$G +
      t$O +
      t$Q +
      t$T0 +
      t$constRecord +
      t$constTearOff +
      t$constInstance +
      K1$0123456789ab +
      $this +
      $add +
      $_get +
      $_set +
      $plus +
      $length +
      $single +
      $map +
      $indexed +
      args +
      opts +
      self +
      core +
      dartx +
      dart_rti +
      _is +
      _as +
      _eval +
      _bind +
      _current +
      _datum +
      _yieldStar +
      let +
      arguments +
      L$s0 +
      x$s0 +
      x$v0 +
      Object$ +
      JSArray;
}

Future<int> waiting<T>(Stream<int> values, {T? value}) async {
  final t$0 = 0;
  final t$1 = 1;
  final t$2 = 2;
  final t$3 = 3;
  final t$w0 = 4;
  final t$w1 = 5;
  final t$w2 = 6;
  final t$w3 = 7;
  final t$e0 = 8;
  final t$e1 = 9;
  final t$e2 = 10;
  final t$e3 = 11;
  final t$ex0 = 12;
  final t$ex1 = 13;
  final t$ex2 = 14;
  final t$ex3 = 15;
  final t$st0 = 16;
  final t$st1 = 17;
  final t$st2 = 18;
  final t$st3 = 19;
  final t$c0 = 20;
  final t$c1 = 21;
  final t$c2 = 22;
  final t$c3 = 23;
  final t$l0 = 24;
  final t$l1 = 25;
  final t$l2 = 26;
  final t$l3 = 27;
  final t$body = 28;
  final t$code = 29;
  final t$completer = 30;
  final t$controller = 31;
  final t$err = 32;
  final t$gen = 33;
  final t$it = 34;
  final t$r = 35;
  final t$res = 36;
  final t$self = 37;
  final t$m0 = 38;
  final T$0 = 39;
  final t$R = 40;
  final t$M = 41;
  final t$P = 42;
  final t$C = 43;
  final t$G = 44;
  final t$O = 45;
  final t$Q = 46;
  final t$T0 = 47;
  final t$constRecord = 48;
  final t$constTearOff = 49;
  final t$constInstance = 50;
  final K1$0123456789ab = 51;
  final $this = 52;
  final $add = 53;
  final $_get = 54;
  final $_set = 55;
  final $plus = 56;
  final $length = 57;
  final $single = 58;
  final $map = 59;
  final $indexed = 60;
  final args = 61;
  final opts = 62;
  final self = 63;
  final core = 64;
  final dartx = 65;
  final dart_rti = 66;
  final _is = 67;
  final _as = 68;
  final _eval = 69;
  final _bind = 70;
  final _current = 71;
  final _datum = 72;
  final _yieldStar = 73;
  final let = 74;
  final arguments = 75;
  final L$s0 = 76;
  final x$s0 = 77;
  final x$v0 = 78;
  final Object$ = 79;
  final JSArray = 80;

  var total = await later(1) + await later(2);
  await for (final x in values) {
    total += x;
  }
  try {
    final list = [
      await later(3),
      ...await Future.value([4])
    ];
    total += list.first + (await later(5)).bitLength;
    if (total > 0) throw total;
  } on int catch (e) {
    total += e + await later(1);
  } finally {
    await null;
    total++;
  }
  for (var i = 0; i < 2; i++) {
    if (await later(i) == 1) continue;
    total += (Box()..a = await later(i + 1)).a;
  }
  return total +
      t$0 +
      t$1 +
      t$2 +
      t$3 +
      t$w0 +
      t$w1 +
      t$w2 +
      t$w3 +
      t$e0 +
      t$e1 +
      t$e2 +
      t$e3 +
      t$ex0 +
      t$ex1 +
      t$ex2 +
      t$ex3 +
      t$st0 +
      t$st1 +
      t$st2 +
      t$st3 +
      t$c0 +
      t$c1 +
      t$c2 +
      t$c3 +
      t$l0 +
      t$l1 +
      t$l2 +
      t$l3 +
      t$body +
      t$code +
      t$completer +
      t$controller +
      t$err +
      t$gen +
      t$it +
      t$r +
      t$res +
      t$self +
      t$m0 +
      T$0 +
      t$R +
      t$M +
      t$P +
      t$C +
      t$G +
      t$O +
      t$Q +
      t$T0 +
      t$constRecord +
      t$constTearOff +
      t$constInstance +
      K1$0123456789ab +
      $this +
      $add +
      $_get +
      $_set +
      $plus +
      $length +
      $single +
      $map +
      $indexed +
      args +
      opts +
      self +
      core +
      dartx +
      dart_rti +
      _is +
      _as +
      _eval +
      _bind +
      _current +
      _datum +
      _yieldStar +
      let +
      arguments +
      L$s0 +
      x$s0 +
      x$v0 +
      Object$ +
      JSArray;
}

Iterable<int> steps<T>(Iterable<int> values) sync* {
  final t$0 = 0;
  final t$1 = 1;
  final t$2 = 2;
  final t$3 = 3;
  final t$w0 = 4;
  final t$w1 = 5;
  final t$w2 = 6;
  final t$w3 = 7;
  final t$e0 = 8;
  final t$e1 = 9;
  final t$e2 = 10;
  final t$e3 = 11;
  final t$ex0 = 12;
  final t$ex1 = 13;
  final t$ex2 = 14;
  final t$ex3 = 15;
  final t$st0 = 16;
  final t$st1 = 17;
  final t$st2 = 18;
  final t$st3 = 19;
  final t$c0 = 20;
  final t$c1 = 21;
  final t$c2 = 22;
  final t$c3 = 23;
  final t$l0 = 24;
  final t$l1 = 25;
  final t$l2 = 26;
  final t$l3 = 27;
  final t$body = 28;
  final t$code = 29;
  final t$completer = 30;
  final t$controller = 31;
  final t$err = 32;
  final t$gen = 33;
  final t$it = 34;
  final t$r = 35;
  final t$res = 36;
  final t$self = 37;
  final t$m0 = 38;
  final T$0 = 39;
  final t$R = 40;
  final t$M = 41;
  final t$P = 42;
  final t$C = 43;
  final t$G = 44;
  final t$O = 45;
  final t$Q = 46;
  final t$T0 = 47;
  final t$constRecord = 48;
  final t$constTearOff = 49;
  final t$constInstance = 50;
  final K1$0123456789ab = 51;
  final $this = 52;
  final $add = 53;
  final $_get = 54;
  final $_set = 55;
  final $plus = 56;
  final $length = 57;
  final $single = 58;
  final $map = 59;
  final $indexed = 60;
  final args = 61;
  final opts = 62;
  final self = 63;
  final core = 64;
  final dartx = 65;
  final dart_rti = 66;
  final _is = 67;
  final _as = 68;
  final _eval = 69;
  final _bind = 70;
  final _current = 71;
  final _datum = 72;
  final _yieldStar = 73;
  final let = 74;
  final arguments = 75;
  final L$s0 = 76;
  final x$s0 = 77;
  final x$v0 = 78;
  final Object$ = 79;
  final JSArray = 80;

  yield 1;
  yield* values;
  for (final x in values) {
    if (x.isEven) yield x * 10;
  }
  yield 0 +
      t$0 +
      t$1 +
      t$2 +
      t$3 +
      t$w0 +
      t$w1 +
      t$w2 +
      t$w3 +
      t$e0 +
      t$e1 +
      t$e2 +
      t$e3 +
      t$ex0 +
      t$ex1 +
      t$ex2 +
      t$ex3 +
      t$st0 +
      t$st1 +
      t$st2 +
      t$st3 +
      t$c0 +
      t$c1 +
      t$c2 +
      t$c3 +
      t$l0 +
      t$l1 +
      t$l2 +
      t$l3 +
      t$body +
      t$code +
      t$completer +
      t$controller +
      t$err +
      t$gen +
      t$it +
      t$r +
      t$res +
      t$self +
      t$m0 +
      T$0 +
      t$R +
      t$M +
      t$P +
      t$C +
      t$G +
      t$O +
      t$Q +
      t$T0 +
      t$constRecord +
      t$constTearOff +
      t$constInstance +
      K1$0123456789ab +
      $this +
      $add +
      $_get +
      $_set +
      $plus +
      $length +
      $single +
      $map +
      $indexed +
      args +
      opts +
      self +
      core +
      dartx +
      dart_rti +
      _is +
      _as +
      _eval +
      _bind +
      _current +
      _datum +
      _yieldStar +
      let +
      arguments +
      L$s0 +
      x$s0 +
      x$v0 +
      Object$ +
      JSArray;
}

Stream<int> events<T>(Stream<int> values) async* {
  final t$0 = 0;
  final t$1 = 1;
  final t$2 = 2;
  final t$3 = 3;
  final t$w0 = 4;
  final t$w1 = 5;
  final t$w2 = 6;
  final t$w3 = 7;
  final t$e0 = 8;
  final t$e1 = 9;
  final t$e2 = 10;
  final t$e3 = 11;
  final t$ex0 = 12;
  final t$ex1 = 13;
  final t$ex2 = 14;
  final t$ex3 = 15;
  final t$st0 = 16;
  final t$st1 = 17;
  final t$st2 = 18;
  final t$st3 = 19;
  final t$c0 = 20;
  final t$c1 = 21;
  final t$c2 = 22;
  final t$c3 = 23;
  final t$l0 = 24;
  final t$l1 = 25;
  final t$l2 = 26;
  final t$l3 = 27;
  final t$body = 28;
  final t$code = 29;
  final t$completer = 30;
  final t$controller = 31;
  final t$err = 32;
  final t$gen = 33;
  final t$it = 34;
  final t$r = 35;
  final t$res = 36;
  final t$self = 37;
  final t$m0 = 38;
  final T$0 = 39;
  final t$R = 40;
  final t$M = 41;
  final t$P = 42;
  final t$C = 43;
  final t$G = 44;
  final t$O = 45;
  final t$Q = 46;
  final t$T0 = 47;
  final t$constRecord = 48;
  final t$constTearOff = 49;
  final t$constInstance = 50;
  final K1$0123456789ab = 51;
  final $this = 52;
  final $add = 53;
  final $_get = 54;
  final $_set = 55;
  final $plus = 56;
  final $length = 57;
  final $single = 58;
  final $map = 59;
  final $indexed = 60;
  final args = 61;
  final opts = 62;
  final self = 63;
  final core = 64;
  final dartx = 65;
  final dart_rti = 66;
  final _is = 67;
  final _as = 68;
  final _eval = 69;
  final _bind = 70;
  final _current = 71;
  final _datum = 72;
  final _yieldStar = 73;
  final let = 74;
  final arguments = 75;
  final L$s0 = 76;
  final x$s0 = 77;
  final x$v0 = 78;
  final Object$ = 79;
  final JSArray = 80;

  yield await later(1);
  yield* values;
  yield 0 +
      t$0 +
      t$1 +
      t$2 +
      t$3 +
      t$w0 +
      t$w1 +
      t$w2 +
      t$w3 +
      t$e0 +
      t$e1 +
      t$e2 +
      t$e3 +
      t$ex0 +
      t$ex1 +
      t$ex2 +
      t$ex3 +
      t$st0 +
      t$st1 +
      t$st2 +
      t$st3 +
      t$c0 +
      t$c1 +
      t$c2 +
      t$c3 +
      t$l0 +
      t$l1 +
      t$l2 +
      t$l3 +
      t$body +
      t$code +
      t$completer +
      t$controller +
      t$err +
      t$gen +
      t$it +
      t$r +
      t$res +
      t$self +
      t$m0 +
      T$0 +
      t$R +
      t$M +
      t$P +
      t$C +
      t$G +
      t$O +
      t$Q +
      t$T0 +
      t$constRecord +
      t$constTearOff +
      t$constInstance +
      K1$0123456789ab +
      $this +
      $add +
      $_get +
      $_set +
      $plus +
      $length +
      $single +
      $map +
      $indexed +
      args +
      opts +
      self +
      core +
      dartx +
      dart_rti +
      _is +
      _as +
      _eval +
      _bind +
      _current +
      _datum +
      _yieldStar +
      let +
      arguments +
      L$s0 +
      x$s0 +
      x$v0 +
      Object$ +
      JSArray;
}

int nested(int t) {
  var sum = t;
  {
    var t = 5;
    final box = Box()
      ..a = t
      ..b = 2;
    for (var t in [box.a, box.b]) {
      final next = (Box()..next = (Box()..a = t)).next?.a ?? 0;
      {
        var t = next + 1;
        sum += (Box()
                  ..add(t)
                  ..add(1))
                .a +
            switch ([t]) { [var t] => t, _ => 0 };
      }
      sum += t;
    }
    sum += t;
  }
  return sum;
}

// The parameters of a function hide its type parameters.
int hidden<T>(int T) => T + 1;
int hiddenLocal<T>(T value) {
  final T$1 = 3;
  bool inside<T>(Object? x) {
    final T$1 = 1;
    return x is T && T$1 == 1;
  }

  return inside<String>('x') && value is T ? T$1 : 0;
}

void main() async {
  print('${nested(3)} ${hidden<int>(3)} ${hiddenLocal<int>(1)}');
  print(plain<int>(1, 2));
  print(plain<String>(1, null));
  print(await waiting<int>(Stream.fromIterable([1, 2])));
  print(steps<int>([1, 2]).toList());
  print(await events<int>(Stream.fromIterable([5])).toList());
}
