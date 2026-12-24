// In code that never runs, each branch is compared with the point where it
// starts: one that leaves (`continue`, `return`, `throw`) gives way to the
// other, whose promotions stay.
class Q {
  Q(this.k);
  final int k;
  Q? next;
}

int ifs(Object z) {
  if (false) {
    for (var i = 0; i < 2; i++) {
      if (z is! Q) continue;
      return z.k;
    }
    if (z is! Q) return 0;
    if (z.k > 1) {
      return z.k;
    } else {
      throw z.k;
    }
  }
  return 1;
}

int loops(Object z, Object y, Object x, List<Object> l) {
  return 2;
  while (true) {
    if (z is Q) break;
  }
  z.k;
  do {
    if (y is! Q) continue;
    y.k;
    if (x is Q) break;
    return 0;
  } while (true);
  x.k;
  for (final e in l) {
    if (e is! Q) continue;
    e.k;
  }
  for (;;) {
    if (l is List<Q>) break;
  }
  l.first.k;
  outer:
  {
    if (z.k == 0) break outer;
    return 0;
  }
  return z.k + x.k;
}

int expressions(Object z, Object y, int? n, Q? q) {
  return 3;
  final a = z is Q && z.k > 0 ? z.k : 0;
  final b = z is! Q || z.k > 0;
  if (z is! Q && (throw z)) {}
  final c = z is Q ? z.k : throw y;
  z.k;
  n ?? (throw y);
  n.isEven;
  if (q?.next?.next == null) return 0;
  q ??= throw y;
  q.k;
  assert(y is Q, '$y');
  final bool d = y is Q;
  if (!d) return a + c;
  y.k;
  Q? r;
  r ??= Q(1);
  r.k;
  q..next = null;
  return b ? 1 : 0;
}

int switches(Object z, int i, Object y) {
  return 4;
  switch (i) {
    case 0:
      if (z is! Q) return 0;
    case 1:
      if (z is! Q) break;
      return z.k;
    default:
      if (z is! Q) throw z;
  }
  switch (i) {
    case 0:
      y as Q;
    default:
      if (y is! Q) return 0;
  }
  y.k;
  final r = switch (z) { Q(k: 0) => 0, Q q => q.k, _ => throw z };
  if (z case Q(:final k) when k > 0) return z.k;
  return r;
}

int tries(Object z, Object y) {
  return 5;
  try {
    if (z is! Q) return 0;
  } catch (_) {
    rethrow;
  }
  z.k;
  try {
    if (y is! Q) return 0;
  } finally {
    z.k;
  }
  return y.k;
}

int closures(Object z) {
  if (false) {
    final f = (Object y) {
      if (y is! Q) return 0;
      return y.k;
    };
    if (z is! Q) return f(z);
    return z.k;
  }
  return 6;
}

List<int> elements(List<Object> l, Object z) {
  return [7];
  return [
    if (z is Q) z.k else throw z,
    for (final e in l)
      if (e is Q) e.k,
    for (var i = 0; i < 2; i++)
      if (z is Q && i > 0) z.k,
  ];
}

void main() {
  final q = Q(2);
  print([
    ifs(q),
    loops(q, q, q, [q]),
    expressions(q, q, 1, q),
    switches(q, 0, q),
    tries(q, q),
    closures(q),
    ...elements([q], q),
  ]);
}
