// Attacks: eager enum values (219d5614) across cyclic library imports. Level
// (b04_a) reads const Mark and Kind.k2 from b04_b; Kind (b04_b) reads
// const Glyph from b04_a. Whatever order the libraries are emitted in, one
// enum's eager values are built before the other library's classes exist.
import 'b04_a.dart';
import 'b04_b.dart';

void main() {
  print(describeLevel(Level.low));
  print(describeKind(Kind.k1));
  print(identical(Level.low.kind, Kind.k2));
  print(identical(Kind.k2.glyph, const Glyph("g")));
  print(identical(Level.high.mark, const Mark('m')));
}
