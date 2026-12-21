// Attacks: eager enum values (219d5614). Field initializers creating const
// objects of classes declared later in the library (the class may not be
// defined yet when the enum values are created eagerly), and the
// canonicalization of those consts, done at class-definition time, before
// the module registers its type rules (the doc says dart.const reads the
// reified type, whose rules are added only at module end).

enum Shade {
  light,
  dark;

  final Holder h = const Holder(1);
  final List<Holder> hs = const [Holder(2), Holder(3)];
  final Pair<int, String> pair = const Pair(4, 'four');
  final Set<Holder> set = const {Holder(5)};
  final (int, Holder) rec = const (6, Holder(6));
}

class Holder {
  final int v;
  const Holder(this.v);
  @override
  String toString() => 'H$v';
}

class Pair<A, B> {
  final A a;
  final B b;
  const Pair(this.a, this.b);
}

void main() {
  print(Shade.light.h);
  print(Shade.dark.hs);
  print(identical(Shade.light.h, Shade.dark.h));
  print(identical(Shade.light.h, const Holder(1)));
  print(identical(Shade.light.hs, const [Holder(2), Holder(3)]));
  print(identical(Shade.dark.pair, const Pair(4, 'four')));
  print(Shade.dark.pair is Pair<int, String>);
  print(Shade.dark.pair is Pair<String, int>);
  print(Shade.light.set.contains(const Holder(5)));
  print(Shade.light.rec.$2);
  print(identical(Shade.light.rec.$2, const Holder(6)));
  final m = <Holder, String>{const Holder(1): 'one'};
  print(m[Shade.dark.h]);
}
