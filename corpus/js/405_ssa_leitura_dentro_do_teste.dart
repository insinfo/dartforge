// A field read inside a loop is computed once before it only when the receiver
// is known to have the field there too: what a test, a promotion or a cast says
// of it holds inside them. Other classes have an accessor with the same name.
class A {
  A(this.f);
  final int f;
}

class SubA extends A {
  SubA(super.f);
}

/// Overrides the field of a class whose other subclass keeps it.
class Loud extends A {
  Loud() : super(1);
  @override
  int get f {
    print('Loud.f');
    return 100;
  }
}

class Plain {
  Plain(this.k);
  final int k;
  final Plain? next = null;
}

class PlainToo extends Plain {
  PlainToo(super.k);
}

class Other {
  int get f {
    print('Other.f');
    return 7;
  }

  int get k {
    print('Other.k');
    return 8;
  }
}

int tested(Object o, int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    if (o is Plain) s += o.k;
  }
  return s;
}

int testedNot(Object o, int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    if (o is! Plain) break;
    s += o.k;
  }
  return s;
}

int testedOutside(Object o, int n) {
  var s = 0;
  if (o is Plain) {
    for (var i = 0; i < n; i++) {
      for (var j = 0; j < n; j++) {
        s += o.k;
      }
    }
  }
  return s;
}

int testedBetween(Object o, int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    if (o is Plain) {
      var j = 0;
      while (j++ < n) {
        s += o.k;
      }
    } else {
      s--;
    }
  }
  return s;
}

int testedAnd(Object o, int n, bool b) {
  var i = 0, s = 0;
  while (i < n) {
    if (b && o is Plain && o.k > 1) s += o.k;
    i++;
  }
  return s;
}

int chosen(Object o, int n) {
  var i = 0, s = 0;
  do {
    s += o is Plain ? o.k : 1;
  } while (++i < n);
  return s;
}

int narrower(A a, int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    if (a is SubA) s += a.f;
  }
  return s;
}

int fromDynamic(dynamic o, int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    if (o is Plain) s += o.k;
  }
  return s;
}

int guardedCast(Object o, int n, bool b) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    if (b) s += (o as Plain).k;
  }
  return s;
}

int promotedByCast(Object o, int n, bool b) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    if (!b) continue;
    o as Plain;
    s += o.k;
  }
  return s;
}

int notNull(Plain? p, int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    if (p != null) s += p.k;
  }
  return s;
}

int notNullOutside(Plain? p, int n) {
  if (p == null) return -1;
  var s = 0;
  for (var i = 0; i < n; i++) {
    s += p.k;
  }
  return s;
}

int size(Plain p) => p.k;

int throughCall(Object o, int n) {
  var s = 0;
  for (var i = 0; i < n; i++) {
    if (o is Plain) s += size(o);
  }
  return s;
}

int afterCall(Object o, int n) {
  var s = 0;
  if (o is Plain) s = size(o);
  for (var i = 0; i < n; i++) {
    if (o is PlainToo) s += size(o) + o.k;
  }
  return s;
}

void main() {
  for (final o in <Object>[Plain(3), PlainToo(4), Other(), Loud(), 'x', 5]) {
    print('$o'.length > 100 ? '' : '--');
    for (final n in [0, 2]) {
      print(tested(o, n));
      print(testedNot(o, n));
      print(testedOutside(o, n));
      print(testedBetween(o, n));
      print(testedAnd(o, n, true));
      print(testedAnd(o, n, false));
      print(chosen(o, n));
      print(fromDynamic(o, n));
      print(guardedCast(o, n, o is Plain));
      print(promotedByCast(o, n, o is Plain));
      print(throughCall(o, n));
      print(afterCall(o, n));
    }
  }
  print(fromDynamic(null, 2));
  for (final a in [A(1), SubA(2), Loud()]) {
    print(narrower(a, 3));
    print(tested(a, 1));
  }
  for (final p in [null, Plain(6)]) {
    print(notNull(p, 2));
    print(notNullOutside(p, 2));
  }
}
