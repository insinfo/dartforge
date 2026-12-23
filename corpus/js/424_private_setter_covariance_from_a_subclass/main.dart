// A private field that a subclass makes covariant: only a class of the same
// library can bring the interface member of the same private name.
import 'l424_lib.dart';

class Outside extends Field implements Outer {}

void attempt(String label, Object? Function() body) {
  try {
    print('$label: ${body()}');
  } on TypeError {
    print('$label: TypeError');
  }
}

void main() {
  for (final (label, make) in <(String, G<Object> Function())>[
    ('field', FieldSub.new),
    ('late', LateSub.new),
    ('accessors', AccessorsSub.new),
    ('below', BelowSub.new),
  ]) {
    attempt('$label wrong', () {
      final g = make();
      writeG(g, 'str');
      return readG(g);
    });
    attempt('$label ok', () {
      final g = make();
      writeG(g, 3);
      return readG(g);
    });
  }
  final f = Field();
  bump(f);
  print(readField(f));
  final o = Outside();
  bump(o);
  print(readField(o));
}
