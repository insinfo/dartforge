// Attacks: eager enum values (219d5614). Enum values read from lazy top-level
// and static initializers (some with side effects that log order), from a
// const map keyed by enums, a const set, switch, byName, compareByIndex and
// as keys of a hash map; plus an enum with a mixin and an interface.

final log = <String>[];

final Color favorite = _pick();
Color _pick() {
  log.add('pick');
  return Color.green;
}

mixin Named on Enum {
  String get loud => name.toUpperCase();
}

abstract interface class HasCode {
  int get code;
}

enum Color with Named implements HasCode {
  red,
  green,
  blue;

  static final Color fallback = _fallback();
  static Color _fallback() {
    log.add('fallback');
    return Color.blue;
  }

  static const Map<Color, String> hex = {red: 'f00', green: '0f0', blue: '00f'};

  @override
  int get code => index * 10;
}

class Palette {
  static final List<Color> warm = [Color.red];
  static const Set<Color> cool = {Color.green, Color.blue};
}

void main() {
  log.add('main');
  print(log);
  print(favorite.loud);
  print(Color.fallback.code);
  print(log);
  print(Color.hex[Color.blue]);
  print(Palette.warm.first == Color.red);
  print(Palette.cool.contains(Color.green));
  print(Color.values.byName('blue').index);
  final sorted = [Color.blue, Color.red, Color.green]..sort(Enum.compareByIndex);
  print(sorted.map((c) => c.name).join(','));
  final counts = <Color, int>{};
  for (final c in [Color.red, Color.red, Color.blue]) {
    counts[c] = (counts[c] ?? 0) + 1;
  }
  print(counts[Color.red]);
  print(Color.red.hashCode == Color.red.hashCode);
  print(Color.red == Color.values[0]);
  final HasCode h = Color.blue;
  print(h.code);
  String label(Color c) => switch (c) {
        Color.red => 'R',
        Color.green => 'G',
        Color.blue => 'B',
      };
  print(Color.values.map(label).join());
  print(Color.green.toString());
}
