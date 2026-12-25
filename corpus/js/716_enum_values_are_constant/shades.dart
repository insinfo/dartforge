enum Shade {
  pale(1),
  dark(2);

  const Shade(this.code);
  final int code;
  static const first = pale;
  static const all = values;
  static const pairs = [values, all];
}

typedef Tint = Shade;
const defaultShade = Shade.dark;

extension Value on int {
  static int twice(int value) => value * 2;
  static const base = 3;
}
