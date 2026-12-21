import 'b04_a.dart';

class Mark {
  final String s;
  const Mark(this.s);
}

enum Kind {
  k1,
  k2;

  final Glyph glyph = const Glyph('g');
}

String describeKind(Kind k) => '${k.name}->${k.glyph.g} ${Level.high.name}';
