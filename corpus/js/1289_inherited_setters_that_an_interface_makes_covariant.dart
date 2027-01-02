// sdk-wrong: UP200, language specification, "Covariant Parameters": a parameter of the interface of a class is covariant when the one of a direct superinterface is, in a setter as in a method
// A class inherits a setter or a field, and only an interface makes it covariant: as for
// a method, the value is checked against the type of the inherited one.
abstract class Wide {
  set size(covariant num v);
}

abstract class WideField {
  abstract covariant num size;
}

abstract class WideMethod {
  void size(covariant num v);
}

class WithField {
  int size = 1;
}

class WithSetter {
  int kept = 1;
  int get size => kept;
  set size(int v) => kept = v;
}

mixin WithMixin {
  int size = 1;
}

class WithMethod {
  void size(int v) => print('size $v');
}

class FieldOfWide extends WithField implements Wide {}

class SetterOfWide extends WithSetter implements Wide {}

class MixinOfWide with WithMixin implements Wide {}

class FieldOfField extends WithField implements WideField {}

class MethodOfWide extends WithMethod implements WideMethod {}

class Mock extends WithSetter implements Wide {
  @override
  dynamic noSuchMethod(Invocation i) => print('no member');
}

void attempt(void Function() body) {
  try {
    body();
  } on TypeError {
    print('TypeError');
  }
}

void main() {
  for (final Wide w in [FieldOfWide(), SetterOfWide(), MixinOfWide(), Mock()]) {
    attempt(() {
      w.size = 2;
      print((w as dynamic).size);
    });
    attempt(() => w.size = 2.5);
  }
  final WideField f = FieldOfField();
  attempt(() {
    f.size = 3;
    print(f.size);
  });
  attempt(() => f.size = 3.5);
  final WideMethod m = MethodOfWide();
  attempt(() => m.size(4));
  attempt(() => m.size(4.5));
}
