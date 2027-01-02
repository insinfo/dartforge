// `super` of a mixin over a class that only implements the field.
class Box {
  int? held = 1;
}

class Other {
  int? get held => 7;
  set held(int? v) => print('other $v');
}

mixin Same on Box {
  int? read() => super.held;
  void write(int v) => super.held = v;
}

mixin Plus on Box {
  @override
  int? get held => super.held! + 1;
}

class Z extends Other with Fits, Same {}

mixin Fits implements Box {}

class Y extends Other with Fits, Plus {}

// the interface of the mixin knows nothing of the class with the field
class View {
  int? get held => null;
}

class Field {
  int? held = 3;
}

class Both extends Field implements View {}

mixin Read on View {
  int? read() => super.held;
}

class X extends Both with Read {}

void t(String n, Object? Function() f) {
  try {
    print('$n ${f()}');
  } on StackOverflowError {
    print('$n stack');
  } catch (e) {
    print('$n error');
  }
}

void run() {
  t('same', Z().read);
  t('same write', () {
    Z().write(5);
  });
  t('plus', () => Y().held);
  t('public', X().read);
}
