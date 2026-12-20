// Programs the analyzer refuses, or that a simpler flow analysis would, and
// that the official compilers accept and run: none of them may be refused.
int afterNullCase(String? v) {
  switch (v) {
    case null:
      return 0;
    case final x:
      return x.length;
  }
}

int nullArm(String? v) => switch (v) {
  null => 0,
  final x when x.length > 3 => 10 + x.length,
  var x => x.length,
};

int nullOrEmpty(String? v) => switch (v) {
  null || '' => 0,
  _ => v.length,
};

int defaultAfterNull(String? v) {
  switch (v) {
    case null:
    case '':
      return 0;
    default:
      return v.length;
  }
}

// `covariant` in the interface only: the class gets a checking stub.
class Box {
  String put(int x) => 'put $x';
}

class LooseBox extends Box {
  String put(covariant num x);
}

// A getter `call` of an extension.
class Plain {}

extension Callable on Plain {
  String Function(int) get call =>
      (i) => 'called $i';
}

extension type Id(int i) {
  String Function() get call =>
      () => 'id $i';
}

// The same mixin class extended and mixed in.
mixin class Named {
  String name() => 'named';
}

class Twice extends Named with Named {}

// `1` in a `double` context.
class Meter {
  final double value;
  Meter(this.value);
  Meter operator +(double other) => Meter(value + other);
  Meter operator -(double other) => Meter(value - other);
}

enum Level {
  low(1),
  high(2);

  const Level(this.value);
  final int value;
}

extension OnInt on int {
  static final Object? nothing;
}

// A bound that goes through an alias with an invariant parameter.
typedef Same<X> = X Function(X);

class Bounded<X extends Same<Y>, Y> {
  Type get first => X;
}

// Constant `if` and spread with the condition false.
const flag = bool.fromEnvironment('corpus.282');
const some = [1, 2, 3];

void voidScrutinee(void x) {
  switch (x) {
    default:
      print('default');
  }
}

void main() {
  for (final v in [null, '', 'ab', 'abcd']) {
    print([afterNullCase(v), nullArm(v), nullOrEmpty(v), defaultAfterNull(v)]);
  }
  print(LooseBox().put(3));
  try {
    (LooseBox() as dynamic).put('x');
    print('no check');
  } on TypeError {
    print('checked');
  }
  final plain = Plain();
  print(plain(4));
  print(Plain()(5));
  print(Id(6)());
  print(Twice().name());
  var m = Meter(1);
  m++;
  ++m;
  m--;
  print(m.value > 1.5 && m.value < 2.5);
  print(Level.values.map((l) => l.value).toList());
  print(OnInt.nothing);
  final Bounded b = Bounded();
  print(b.first == Bounded<Same<dynamic>, dynamic>().first);
  const local = [1, 2];
  const list = [if (flag) ...local, if (!flag) ...some, if (flag) 9];
  print(list);
  voidScrutinee(1);
}
