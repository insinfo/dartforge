// Attacks: eager enum values (219d5614). The eager `E.a = new E.new(...)` lines
// are written before `dart.defineLazy(E, {...})` of the class's static
// fields. A field initializer that reads the enum's own `static const`
// (non-primitive, so it is not inlined) sees it before it is defined.

class Tag {
  final String s;
  const Tag(this.s);
  @override
  String toString() => 'Tag($s)';
}

enum E {
  a,
  b;

  static const List<int> base = [1, 2, 3];
  static const Tag defaultTag = Tag('d');
  static const Map<String, int> table = {'k': 7};

  final List<int> l = base;
  final Tag tag = defaultTag;
  final Map<String, int> m = table;
}

void main() {
  print(E.a.l);
  print(E.b.tag);
  print(E.a.m['k']);
  print(identical(E.a.l, E.base));
  print(identical(E.b.tag, E.defaultTag));
  print(identical(E.a.l, const [1, 2, 3]));
  print(E.values.length);
}
