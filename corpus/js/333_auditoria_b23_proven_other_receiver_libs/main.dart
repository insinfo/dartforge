// Attacks: proven arrays read from a non-`this` receiver (d3921f55,
// accessor_inline::single_target): the static class and every class below it
// must reach only Base.xs. Implementations live in ANOTHER library: a class
// implementing Base with a const list, a subclass overriding with a getter,
// a class inheriting noSuchMethod from a superclass (not declaring it) while
// implementing Base, a class getting noSuchMethod from a mixin, and an enum
// implementing Base. Each read uses length, [], isEmpty, for-in and add.
import 'b23_lib.dart';

class Base {
  final List<int> xs = [1];
}

String probe(Base b) {
  final parts = <String>[];
  parts.add('${b.xs.length} ${b.xs[0]} ${b.xs.isEmpty}');
  var s = 0;
  for (final x in b.xs) {
    s += x;
  }
  parts.add('$s');
  try {
    b.xs.add(2);
    parts.add('added ${b.xs.length}');
  } on UnsupportedError {
    parts.add('UnsupportedError');
  }
  return parts.join(' | ');
}

String probeWrapped(Wrapper w) {
  try {
    w.inner.xs.add(3);
    return 'added ${w.inner.xs.length}';
  } on UnsupportedError {
    return 'UnsupportedError ${w.inner.xs[0]}';
  }
}

void main() {
  print(probe(Base()));
  for (final o in others()) {
    print(probe(o));
  }
  for (final o in others()) {
    print(probeWrapped(Wrapper(o)));
  }
  final local = Base();
  final alias = local.xs;
  alias.add(4);
  print('${local.xs.length} ${alias.length}');
}
