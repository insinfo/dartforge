// The same local read before, inside and after a pattern that promotes it, in
// every representation (`int?`, `double?`, `bool?`, object, record), captured,
// written again, in loops, `try` and generics.
import 'dart:async';

sealed class Node {}

class Leaf extends Node {
  final int? v;
  Leaf(this.v);
}

class Pair extends Node {
  final Node a, b;
  Pair(this.a, this.b);
}

int sum(Node? n) => switch (n) {
      null => 0,
      Leaf(v: null) => 1,
      Leaf(:final v) => v!,
      Pair(a: Leaf(v: final x?), :final b) when x > 5 => x * 10 + sum(b),
      Pair(:final a, :final b) => sum(a) + sum(b),
    };

String rewritten(int? v) {
  final out = <Object?>[v];
  switch (v) {
    case null:
      v = 10;
      out.add(v + 1);
    case 1 || 2:
      out.add(v.isEven);
      v = null;
    default:
      out.add(v ~/ 2);
      v += 1;
  }
  out.add(v);
  if (v case null) {
    v = 3;
  }
  out.add(v * 2);
  return '$out';
}

double doubles(List<double?> l) {
  var t = 0.0;
  double? last;
  for (final x in l) {
    switch (x) {
      case null:
        last = null;
      case < 0:
        t -= x;
        last = x;
      case final y when y == 1:
        t += y * 100;
      case _:
        t += x;
        last = x;
    }
  }
  return switch (last) { null => t, _ => t + last };
}

String flags(bool? a, bool b) => switch ((a, b)) {
      (null, true) => 'n1',
      (null, false) => 'n0',
      (true, _) when b => 'both',
      (final x, _) => '${!x!}',
    };

int captured(int? v) {
  int Function() f = () => -1;
  switch (v) {
    case null:
      f = () => v == null ? 0 : v! + 100;
      v = 7;
    case final x:
      f = () => x + v!;
      v = v! + 1;
  }
  return f();
}

T first<T>(T? v, T other) {
  switch (v) {
    case null:
      return other;
    default:
      return v;
  }
}

int bounded<T extends num?>(T v) => switch (v) {
      null => 0,
      int() => v.isEven ? 2 : 1,
      double() => v.floor(),
      _ => throw 'other',
    };

Future<int> future(FutureOr<int>? v) async => switch (v) {
      null => -1,
      int() => v + 1,
      Future<int>() => (await v) + 2,
    };

int inTry(Object? o) {
  try {
    switch (o) {
      case null:
        throw 'null';
      case int() when o < 0:
        throw o;
      case int():
        return o + 1;
      case String(length: > 2):
        return o.length;
      default:
        return o.hashCode == o.hashCode ? 50 : 0;
    }
  } catch (e) {
    return e is int ? -e : -1;
  } finally {
    o = 'done';
  }
}

int recordFields((int?, {double? d})? r) {
  switch (r) {
    case null:
      return 0;
    case (null, d: null):
      return 1;
    case (final a?, d: null):
      return a;
    case (null, d: final d?):
      return d.round();
    default:
      return r.$1! + r.d!.round();
  }
}

String lists(List<int?>? l) => switch (l) {
      null => 'null',
      [] => 'empty',
      [null] => 'one null',
      [final a?, ...final rest] => '${a + 1} ${rest.length}',
      [null, ..., final z] when z != null => 'last ${z + 1}',
      _ => 'length ${l.length}',
    };

int whileCase(int? Function() next) {
  var t = 0;
  while (true) {
    final v = next();
    if (v case final x? when x < 100) {
      t += x;
    } else if (v == null) {
      return t;
    } else {
      t += v ~/ 100;
    }
  }
}

int? field;
int global() => switch (field) { null => 0, final f => f + 1 };

void main() async {
  print([null, Leaf(null), Leaf(4), Pair(Leaf(6), Leaf(1)), Pair(Leaf(2), Leaf(null))]
      .map(sum)
      .toList());
  print([null, 1, 2, 9].map(rewritten).toList());
  print([
    doubles([1, null, 2.5, -3]),
    doubles([1.5, null]),
    doubles([])
  ]);
  print([
    flags(null, true),
    flags(null, false),
    flags(true, true),
    flags(true, false),
    flags(false, true)
  ]);
  print([captured(null), captured(4)]);
  print([
    first<int>(null, 3),
    first(4, 5),
    first<String?>(null, null),
    first('a', 'b'),
    first(1.5, 2)
  ]);
  print([bounded(null), bounded(3), bounded(4), bounded(2.75)]);
  print([await future(null), await future(4), await future(Future.value(5))]);
  print([null, -4, 8, 'abc', 'a', 1.5].map(inTry).toList());
  print([
    recordFields(null),
    recordFields((null, d: null)),
    recordFields((7, d: null)),
    recordFields((null, d: 2.6)),
    recordFields((3, d: 1.2)),
  ]);
  print([
    null,
    <int?>[],
    [null],
    [1, 2],
    [null, 3],
    [null, null],
    [null, 1, null]
  ].map(lists).toList());
  final values = [5, 250, 7, null].iterator;
  print(whileCase(() => (values..moveNext()).current));
  print(global());
  field = 4;
  print(global());
}
