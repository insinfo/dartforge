// Classes the initial file holds only for a static member (or for a subclass), made by a part only.
int ofField() => 1;
int ofLate() => 2;
int ofMethod() => 3;
int ofGetter() => 4;
int ofDefault() => 5;
int ofSuperclass() => 6;
int ofMixin() => 7;
int ofInitializer() => 8;
int ofFactory() => 9;
int ofConstant() => 10;

const int Function() constant = ofConstant;

class Plain {
  static int count = 0;
  final int field = ofField();
  late final int lazy = ofLate();
  final int given;
  Plain() : given = ofInitializer();
  int method() => ofMethod();
  int get getter => ofGetter();
  int call([int Function() f = ofDefault]) => f();
}

class Base {
  static String name() => 'Base';
  final int above = ofSuperclass();
}

class Below extends Base {}

mixin M {
  final int mixed = ofMixin();
}

class WithMixin with M {
  static int started = 0;
  final List<int Function()> all = const [constant];
}

class Held {
  static Held? last;
  final int value;
  Held._(this.value);
  factory Held() => last = Held._(ofFactory());
}

List<int> use() {
  final plain = Plain();
  return [
    plain.field,
    plain.lazy,
    plain.method(),
    plain.getter,
    plain(),
    Below().above,
    WithMixin().mixed,
    plain.given,
    Held().value,
    WithMixin().all[0](),
  ];
}
