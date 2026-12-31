// Constructs for which the emitter makes names of its own: temporaries, labels,
// parameters of closures, aliases of members. The comments inside the functions
// are the places where the test declares and reads locals that have those names
// (`locals_named_like_the_names_of_the_emitter`, in `tests/basic.rs`).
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

int plain<T extends Object>(int first, T? value /*parameters*/) {
  /*locals*/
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
  return n + (same_ == value ? 1 : 0) /*sum*/;
}

Future<int> waiting<T>(Stream<int> values, {T? value}) async {
  /*locals*/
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
  return total /*sum*/;
}

Iterable<int> steps<T>(Iterable<int> values) sync* {
  /*locals*/
  yield 1;
  yield* values;
  for (final x in values) {
    if (x.isEven) yield x * 10;
  }
  yield 0 /*sum*/;
}

Stream<int> events<T>(Stream<int> values) async* {
  /*locals*/
  yield await later(1);
  yield* values;
  yield 0 /*sum*/;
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
