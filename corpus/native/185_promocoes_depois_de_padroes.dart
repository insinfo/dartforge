// Promotions the pattern flow gives after a case that did not match: the
// value is read in the representation it has, not in that of the promoted type.
sealed class Sh {
  const Sh();
}

class Ci extends Sh {
  final double r;
  const Ci(this.r);
}

class Sq extends Sh {
  final int? side;
  const Sq(this.side);
}

int i1(int? v) {
  switch (v) {
    case null:
      return -1;
    case 0:
      return 0;
    case final x when x > 10:
      return x * 2;
    default:
      return v + 1;
  }
}

double d1(double? v) => switch (v) { null => 0, 0.5 => 5, _ => v / 2 };
bool b1(bool? v) => switch (v) { null => false, _ => !v };
String s1(Object? o) {
  if (o case null) return 'null';
  return o.toString();
}

String s2(Object o) {
  switch (o) {
    case int():
      return 'int ${o + 1}';
    case String():
      return o.toUpperCase();
    case List<int> l when l.isNotEmpty:
      return 'l${l.first}';
    default:
      return 'other';
  }
}

num n1(num? n) {
  if (n case int? _) {
    return n == null
        ? -1
        : n.isEven
            ? 1
            : 2;
  }
  return n.floor();
}

String sh(Sh s) => switch (s) {
      Ci(:final r) => 'c${s.r + r}',
      Sq(side: null) => 'none',
      Sq(:final side?) => 'q${side + 1}'
    };
int loop(List<int?> l) {
  var t = 0;
  for (final x in l) {
    switch (x) {
      case null:
        continue;
      case 3:
        t += 100;
      default:
        t += x;
    }
  }
  return t;
}

int cap(int? v) {
  switch (v) {
    case null:
      return 0;
    default:
      final f = () => v + 1;
      return f();
  }
}

int mut(int? v) {
  switch (v) {
    case null:
      v = 4;
    default:
      v = v + 1;
  }
  return v;
}

(int, int) tup(int? a, int? b) => switch ((a, b)) {
      (null, null) => (0, 0),
      (final x?, null) => (x, 0),
      (null, final y?) => (0, y),
      (final x?, final y?) => (x, y)
    };
int lbl(int? v) {
  switch (v) {
    case null:
      continue z;
    case 1:
      return 1;
    z:
    case 2:
      return v == null ? 20 : 2;
    default:
      return v;
  }
}

int ifc(int? v) {
  if (v case null) {
    return -1;
  } else {
    return v * 3;
  }
}

int orp(int? v) => switch (v) { null || 0 => 0, _ => v % 7 };
int nv(int? v) {
  if (v case final x? when x > 2) return x;
  return v ?? -5;
}

Future<int> asy(int? v) async {
  switch (v) {
    case null:
      return 0;
    default:
      await null;
      return v + 1;
  }
}

Iterable<int> gen(int? v) sync* {
  switch (v) {
    case null:
      yield 0;
    default:
      yield v;
      yield v + 1;
  }
}

class Fld {
  final int? _f;
  Fld(this._f);
  int get() => switch (_f) { null => 0, _ => _f + 1 };
}

void main() async {
  print([null, 0, 5, 11].map(i1).toList());
  print([null, .5, 3.0].map(d1).toList());
  print([null, true, false].map(b1).toList());
  print([null, 1, 'a'].map(s1).toList());
  print([
    1,
    'a',
    [4],
    <int>[],
    2.5
  ].map((o) => s2(o)).toList());
  print([null, 1, 2, 2.5].map(n1).toList());
  print([Ci(1), Sq(null), Sq(4)].map(sh).toList());
  print('${loop([
        null,
        1,
        3,
        4
      ])} ${cap(null)} ${cap(3)} ${mut(null)} ${mut(7)} ${tup(null, 2)} ${tup(3, 4)} ${tup(5, null)}');
  print('${[
    null,
    1,
    2,
    3
  ].map(lbl).toList()} ${ifc(null)} ${ifc(2)} ${orp(null)} ${orp(9)} ${nv(null)} ${nv(1)} ${nv(3)}');
  print(
      '${await asy(null)} ${await asy(3)} ${gen(null).toList()} ${gen(4).toList()} ${Fld(null).get()} ${Fld(8).get()}');
}
