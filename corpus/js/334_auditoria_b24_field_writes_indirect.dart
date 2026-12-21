// Attacks: field_writes.rs (current code, §16.10): non-final list fields
// whose every write is a fresh literal or null are proven arrays. Indirect
// writes that must spoil the proof: through `dynamic` (also in a cascade and
// a compound `??=`), a redirecting constructor passing a const list into a
// field parameter, a field parameter's const default, a super parameter,
// an initializer list entry, a forwarding setter fed a fixed list, an
// extension setter, `super.field =` from a subclass, and `+=`.

class Dyn {
  List<int> viaDynamic = [];
  List<int> viaCascade = [];
  List<int>? viaIfNull;
}

class Ctor {
  List<int> fromRedirect;
  List<int> fromDefault;
  Ctor(this.fromRedirect, [this.fromDefault = const [0]]);
  Ctor.empty() : this(const []);
}

class Parent {
  List<int> fromSuper;
  Parent(this.fromSuper);
}

class Child extends Parent {
  Child(super.fromSuper);
}

class Init {
  List<int> fromInit;
  Init() : fromInit = List.unmodifiable([1]);
}

class Fwd {
  List<int> _store = [];
  set store(List<int> v) => _store = v;
  List<int> get store => _store;
  String add() => tryAdd(() => _store.add(1), _store);
}

class Ext {
  List<int> data = [];
  String add() => tryAdd(() => data.add(1), data);
}

extension on Ext {
  set dataFixed(int n) => data = List.filled(n, 0);
}

class SuperWrite {
  List<int> data = [];
  String add() => tryAdd(() => data.add(1), data);
}

class SubWrite extends SuperWrite {
  void freeze() {
    super.data = const [4];
  }
}

class PlusEq {
  List<int> data = [];
  String add() => tryAdd(() => data.add(1), data);
}

String tryAdd(void Function() f, List<int> l) {
  try {
    f();
    return 'ok ${l.length}';
  } on UnsupportedError {
    return 'UnsupportedError ${l.length}';
  }
}

void main() {
  final d = Dyn();
  (d as dynamic).viaDynamic = const [1];
  print(tryAdd(() => d.viaDynamic.add(2), d.viaDynamic));
  dynamic dd = d;
  dd..viaCascade = List.filled(1, 0);
  print(tryAdd(() => d.viaCascade.add(2), d.viaCascade));
  dd.viaIfNull ??= const [3];
  print(tryAdd(() => d.viaIfNull!.add(2), d.viaIfNull!));

  final c = Ctor.empty();
  print(tryAdd(() => c.fromRedirect.add(1), c.fromRedirect));
  print(tryAdd(() => c.fromDefault.add(1), c.fromDefault));
  final ch = Child(const [5]);
  print(tryAdd(() => ch.fromSuper.add(1), ch.fromSuper));
  final i = Init();
  print(tryAdd(() => i.fromInit.add(1), i.fromInit));

  final f = Fwd();
  f.store = List.filled(2, 0);
  print(f.add());
  final e = Ext();
  e.dataFixed = 3;
  print(e.add());
  final s = SubWrite();
  s.freeze();
  print(s.add());
  final p = PlusEq();
  p.data += [1];
  print(p.add());
}
