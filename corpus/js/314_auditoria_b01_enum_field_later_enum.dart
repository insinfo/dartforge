// Attacks: eager enum values (219d5614, module.rs). The condition only checks
// "no arguments, unnamed constructor, not generic"; it does not check that the
// constructor "only stores index and name". Here the enum A (declared first)
// has a field initializer that reads a value of enum B (declared later): with
// eager creation, B (or B.p) may not exist yet when A's values are built.

enum A {
  x,
  y;

  final B partner = B.p;
  final List<B> both = const [B.p, B.q];
}

enum B { p, q }

void main() {
  print(A.x.partner);
  print(A.y.partner.index);
  print(identical(A.x.partner, B.p));
  print(A.x.both.length);
  print(identical(A.x.both, A.y.both));
  print(identical(A.x.both, const [B.p, B.q]));
  print(A.values.map((a) => '${a.name}:${a.partner.name}').join(','));
}
