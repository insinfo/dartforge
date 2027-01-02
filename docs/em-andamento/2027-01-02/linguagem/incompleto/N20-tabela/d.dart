// The order of the named arguments in an `Invocation` and in the text of an error, by
// every route: dynamic calls, forwarders, tear-offs and `Function.apply`.
class I {
  int m(int p, {int? z, int? b, int? a}) => 0;
  void n({required int y, int c = 4}) {}
}

class F implements I {
  @override
  noSuchMethod(Invocation i) {
    print(
        '${i.memberName} ${i.positionalArguments} ${i.namedArguments} ${i.typeArguments}');
    return 1;
  }
}

class G {
  @override
  noSuchMethod(Invocation i) {
    print(
        '${i.memberName} ${i.positionalArguments} ${i.namedArguments} ${i.namedArguments.keys.toList()} ${i.typeArguments}');
    return null;
  }
}

class H extends G {
  int q({int? z, int? a}) => 1;
  sup() => super.noSuchMethod(Invocation.method(#k, [1], {#z: 1, #b: 2}));
}

class J {
  @override
  noSuchMethod(Invocation i) {
    print('J ${i.memberName} ${i.namedArguments}');
    return null;
  }
}

void t(Object? Function() f) {
  try {
    print(f());
  } catch (e) {
    print('$e'.split('\n').where((l) => !l.startsWith('Receiver')).join(' ~ '));
  }
}

void main() {
  F().m(1, z: 1, a: 2);
  F().m(1);
  F().n(y: 3);
  F().n(c: 1, y: 3);
  dynamic d = F();
  t(() => d.m(1, z: 1, a: 2));
  t(() => d.m(z: 1, a: 2));
  t(() => d.m(1, z: 1, a: 2, q: 3));
  dynamic g = G();
  t(() => g.x<int>(1, z: 1, b: 2, _p: 3, A: 4));
  t(() => g(z: 1, b: 2));
  dynamic h = H();
  t(() => h.q(z: 1, b: 2));
  t(() => h.q(1, z: 1, a: 2));
  t(() => h.sup());
  final f = F();
  final tear = f.m;
  t(() => tear(1, z: 1, a: 2));
  t(() => Function.apply(tear, [1], {#z: 1, #a: 2}));
  t(() => Function.apply(tear, [], {#z: 1, #a: 2}));
  t(() => Function.apply(f.n, [], {#y: 1, #c: 2}));
  t(() => (J() as dynamic)(z: 1, a: 2));
  int loc({int? z, int? a}) => 10 * (z ?? 0) + (a ?? 0);
  t(() => Function.apply(loc, [], {#z: 1, #a: 2}));
  t(() => Function.apply(loc, [], {#a: 2, #z: 1}));
  t(() => Function.apply(loc, null, {#a: 2, #q: 1}));
  t(() => (loc as dynamic)(z: 1, q: 3, a: 2));
}
