// Attacks `single_target` through an enum: `enum E implements C` gets `index`
// from the SDK's `_Enum` (a field), which is not a subtype of `C`, so the
// getter `C.index => v` looks like the only target and could be inlined as
// `recv.v`. The VM answers E's real index.

class C {
  final int v;
  const C(this.v);
  int get index => v;
  int get twice => v + v; // not inlinable (arithmetic): control
}

enum E implements C {
  a(70),
  b(80);

  const E(this.v);
  @override
  final int v;
  @override
  int get twice => 0;
}

int idx(C c) => c.index;

void main() {
  final list = <C>[const C(5), E.a, E.b];
  for (final c in list) {
    print('index=${idx(c)} twice=${c.twice}');
  }
  C c = E.b;
  print(c.index);
}
