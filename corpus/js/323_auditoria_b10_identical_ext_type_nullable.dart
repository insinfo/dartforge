// ddc-wrong: dartdevc 3.6.2 does not find the key null of an identity map with a hole of a list, which is undefined; the VM and dart2js are right.
// Attacks: `identical(a, b)` emitted as `a === b` when either side is
// statically non-nullable (d3921f55, call.rs). An extension type whose
// representation is nullable (and that does not implement Object) is
// potentially nullable, but the emitter's Ty has no extension-type variant: if
// it is typed as a non-nullable interface, identical becomes `===`. The JS
// value may be `undefined` (a growable List<int?> whose length was raised has
// holes) on one side and `null` on the other; Dart says identical(null, null).

extension type Opt(int? v) {}

extension type Box<T>(T value) {}

bool sameOpt(Opt a, Opt b) => identical(a, b);
bool sameBox(Box<int?> a, Box<int?> b) => identical(a, b);

void main() {
  final holes = <int?>[1];
  holes.length = 3;
  final Opt fromHole = Opt(holes[1]);
  final Opt fromNull = Opt(null);
  print(holes[1] == null);
  print(identical(holes[1], null));
  print(identical(fromHole, fromNull));
  print(sameOpt(fromHole, fromNull));
  print(sameOpt(Opt(holes[2]), Opt(holes[1])));
  print(sameOpt(Opt(1), Opt(1)));
  print(sameOpt(Opt(1), fromNull));
  print(sameBox(Box(holes[2]), Box(null)));
  final Box<int?> bh = Box(holes[1]);
  final Box<int?> bn = Box(null);
  print(identical(bh, bn));
  print(identical(bh.value, bn.value));
  final m = <int?, String>{null: 'null-key'};
  print(m[holes[1]]);
  print(m.containsKey(fromHole.v));
}
