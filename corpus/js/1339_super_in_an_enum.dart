// `super` in an enum, and in a mixin that an enum applies, reaches the members of `Object`.
// N411.

enum Color {
  red,
  blue;

  int get above => super.hashCode;
  Type get type => super.runtimeType;
  bool equals(Object other) => super == other;
  String get text => super.toString();
  Object get detached => super.noSuchMethod;
  dynamic call(Invocation i) => super.noSuchMethod(i);
}

mixin Hashed on Enum {
  int get hashed => super.hashCode;
  int get position => super.index;
  String get written => super.toString();
}

mixin Plain {
  int get plain => super.hashCode;
  Type get plainType => super.runtimeType;
}

enum Shape with Hashed, Plain {
  square('s'),
  circle('c');

  const Shape(this.letter);
  final String letter;

  int get above => super.hashCode + super.hashed - super.plain;
}

enum Loud {
  one;

  @override
  dynamic noSuchMethod(Invocation i) {
    final above = super.noSuchMethod;
    return above(i);
  }
}

void main() {
  for (final c in Color.values) {
    print([c.above == c.hashCode, c.type == Color, c.equals(c), c.equals(Color.red), c.text]);
    print(c.detached == c.noSuchMethod);
    try {
      c(Invocation.getter(#missing));
    } on NoSuchMethodError {
      print('refused');
    }
  }
  try {
    (Loud.one as dynamic).missing;
  } on NoSuchMethodError {
    print('refused above');
  }
  for (final s in Shape.values) {
    print([s.hashed == s.hashCode, s.position, s.written]);
    print([s.plain == s.hashCode, s.plainType == Shape, s.above == s.hashCode, s.letter]);
  }
}
