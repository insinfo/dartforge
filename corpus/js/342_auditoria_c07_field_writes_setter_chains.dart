// field_writes: forwarding setters followed only one level.
// (a) setter -> setter -> field: the non-fresh write to `a` spoils fields
//     NAMED `b` (none), not `_store` behind setter `b`.
// (b) an overriding setter forwarding to `super.items = v`: same.
// (c) compound `??=` with a const list through a getter/setter pair (and a
//     getter declared in the subclass, setter in the superclass).

class Chain {
  List<int> _store = [];
  set a(List<int> v) => b = v;
  set b(List<int> v) => _store = v;
  void add(int x) => _store.add(x);
  int get len => _store.length;
}

class Base {
  List<int> _items = [];
  set items(List<int> v) => _items = v;
  void add(int x) => _items.add(x);
  int get len => _items.length;
}

class Sub extends Base {
  @override
  set items(List<int> v) => super.items = v;
}

class Pair {
  List<int>? _m;
  List<int>? get maybe => _m;
  set maybe(List<int>? v) => _m = v;
  int addM(int x) {
    final m = _m;
    if (m == null) return -1;
    m.add(x);
    return m.length;
  }
}

class SetterOnly {
  List<int>? _q;
  set q(List<int>? v) => _q = v;
  int addQ(int x) {
    final q = _q;
    if (q == null) return -1;
    q.add(x);
    return q.length;
  }
}

class GetterSub extends SetterOnly {
  List<int>? get q => _q;
}

String attempt(Object? Function() f) {
  try {
    return 'ok ${f()}';
  } on UnsupportedError {
    return 'UnsupportedError';
  } on TypeError {
    return 'TypeError';
  } on Error {
    return 'Error';
  }
}

void main() {
  final c = Chain();
  c.add(1);
  c.a = const [1, 2];
  print(['chain', attempt(() => c.add(3)), c.len]);

  final s = Sub();
  s.add(1);
  s.items = const [7];
  print(['super', attempt(() => s.add(3)), s.len]);
  s.items = List<int>.filled(1, 0);
  print(['superFixed', attempt(() => s.add(3)), s.len]);

  final p = Pair();
  p.maybe ??= const [5];
  print(['ifNull', attempt(() => p.addM(6))]);

  final g = GetterSub();
  g.q ??= const [8];
  print(['getterSub', attempt(() => g.addQ(9))]);
  g.q = null;
  g.q ??= [];
  print(['getterSubFresh', attempt(() => g.addQ(9))]);
}
