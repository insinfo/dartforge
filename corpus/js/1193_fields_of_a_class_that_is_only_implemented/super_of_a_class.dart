// `super` in an enum and in a class over a chain of superclasses
enum E {
  a,
  b;

  int up() => super.index + 10;
}

mixin Extra on Enum {
  int get extra => super.index + 20;
}

enum F with Extra {
  c,
  d;

  int up() => super.extra + super.index;
}

class Storage {
  final int? held = 7;
  int? kept = 1;
}

class Gap extends Storage {}

class Contract {
  final int? held = 11;
  int? kept = 2;
}

class Parent extends Gap implements Contract {}

class Child extends Parent {
  int? read() => super.held;
  int? write(int v) => super.kept = v;
  int? add(int v) => super.kept = super.kept! + v;
  Future<int?> later() async {
    await null;
    super.kept = 30;
    return super.kept! + super.held!;
  }
}

Future<void> run() async {
  print([E.b.up(), F.d.up(), F.c.extra]);
  final c = Child();
  print([c.held, c.read(), c.write(4), c.kept, c.add(5), c.kept]);
  print([await c.later(), c.kept]);
}
