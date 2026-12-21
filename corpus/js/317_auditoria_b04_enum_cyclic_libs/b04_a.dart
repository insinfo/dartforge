import 'b04_b.dart';

class Glyph {
  final String g;
  const Glyph(this.g);
}

enum Level {
  low,
  high;

  final Mark mark = const Mark('m');
  final Kind kind = Kind.k2;
}

String describeLevel(Level l) => '${l.name}/${l.mark.s}/${l.kind.name}';
