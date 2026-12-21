// Attacks the "receiver evaluated once, at the same point" rule of inlined
// getters/setters/empty calls: receivers with effects, compound assignment,
// ++, cascades, null-aware access, getters that mention `this` twice
// (operation bodies), the value of an assignment expression, the order
// between the receiver, the value and the setter's chain, and JS bitwise
// semantics of the inlined operation getters (values >= 2^31, precedence of
// `&` vs `!=`).

final List<String> log = <String>[];

class Data {
  int flags;
  Data(this.flags);
}

class V {
  final Data _d;
  final int a;
  final int b;
  V(this._d, this.a, this.b);
  int get flags => _d.flags; // chain, this once
  set flags(int f) => _d.flags = f; // setter on final chain
  bool get same => a == b; // operation, this twice
  bool get bit => flags & 4 != 0; // nested inline + precedence
  int get both => a & b; // bitwise result (unsigned in JS semantics)
  bool get high => a & b == b; // == binds weaker than & in Dart
  bool get cmp => a >= b;
  void nothing() {}
}

int n = 0;
V make(String tag, V v) {
  log.add('make$tag#${n++}');
  return v;
}

int val(String tag, int x) {
  log.add('val$tag');
  return x;
}

V? maybe(V? v) {
  log.add('maybe');
  return v;
}

void main() {
  final v = V(Data(5), 0x80000005, 0x80000001);
  final w = V(Data(0), 3, 3);

  // Receiver with effects, read once.
  print(make('A', v).flags);
  print(make('B', w).same);
  print(make('C', v).bit);
  print(make('D', v).both);
  print(make('E', v).high);
  print(make('F', v).cmp);
  make('G', v).nothing();

  // Setter: receiver, then value, then the chain (no visible chain effect).
  make('H', v).flags = val('H', 12);
  print(v.flags);
  final r = (make('I', v).flags = val('I', 13));
  print(r);

  // Compound assignment and ++ through inlined getter+setter.
  make('J', v).flags += val('J', 1);
  make('K', v).flags++;
  ++make('L', v).flags;
  final post = make('M', v).flags--;
  print('post=$post now=${v.flags}');
  make('N', v).flags |= 0x40000000;
  print(v.flags);

  // Cascades.
  final c = make('O', w)
    ..flags = val('O1', 1)
    ..flags += val('O2', 2)
    ..nothing();
  print(c.flags);

  // Null-aware.
  print(maybe(v)?.flags);
  print(maybe(null)?.flags);
  maybe(v)?.flags = val('P', 99);
  maybe(null)?.flags = val('Q', 100); // value not evaluated
  print(v.flags);
  maybe(w)?.nothing();

  // ??= on a nullable inlined read is not possible (non-null), but on the
  // getter result via a local:
  int? local;
  local ??= v.flags;
  print(local);

  print(log.join(' '));
}
