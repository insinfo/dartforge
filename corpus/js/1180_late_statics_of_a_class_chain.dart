// JS316. The `late` statics of a class and of its superclass with the same name
// are different variables: writing one does not initialize the other.
int runs = 0;

class A {
  static late int plain;
  static late final int fixed;
  static late int? empty;
  static late final int? fixedEmpty;
  static late int started = 10 + runs++;
  static late int? startedEmpty = runs++ < 0 ? 0 : null;
}

class B extends A {
  static late int plain;
  static late final int fixed;
  static late int? empty;
  static late final int? fixedEmpty;
  static late int started = 20 + runs++;
  static late int? startedEmpty = 30 + runs++;
}

mixin M {}

class C extends B with M {
  static late int plain;
}

enum E {
  one;

  static late int plain;
}

void show(String name, Object? Function() read) {
  try {
    print('$name ${read()}');
  } on Error catch (e) {
    print('$name ${'$e'.split(':').first}');
  }
}

void main() {
  A.plain = 1;
  A.fixed = 2;
  A.empty = 3;
  A.fixedEmpty = null;
  show('A.started', () => A.started);
  show('A.startedEmpty', () => A.startedEmpty);
  show('B.plain', () => B.plain);
  show('B.fixed', () => B.fixed);
  show('B.empty', () => B.empty);
  show('B.fixedEmpty', () => B.fixedEmpty);
  show('B.started', () => B.started);
  show('B.startedEmpty', () => B.startedEmpty);
  show('C.plain', () => C.plain);
  show('E.plain', () => E.plain);
  B.plain = 4;
  B.fixed = 5;
  B.empty = null;
  B.fixedEmpty = 6;
  show('C.plain', () => C.plain);
  C.plain = 7;
  E.plain = 8;
  show('B.fixed again', () => B.fixed = 9);
  print([A.plain, A.fixed, A.empty, A.fixedEmpty, A.started, A.startedEmpty]);
  print([B.plain, B.fixed, B.empty, B.fixedEmpty, B.started, B.startedEmpty]);
  print([C.plain, E.plain, runs]);
}
