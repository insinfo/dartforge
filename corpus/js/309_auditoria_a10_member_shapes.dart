// Attacks the shape checks of inlined accessors and of stable fields:
// a getter overridden by a field and a field overridden by a getter, an
// override of only the setter (or only the getter) of a pair, a covariant
// field, a covariant setter parameter, an implicit-`this` extension member
// inside a getter body, a `static const` of a superclass with the name of a
// subclass instance member, `super.x` of an inlinable getter, and a getter
// whose body reads a getter returning a function (tear-off).

final List<String> log = <String>[];

class P {
  final int v;
  int _w = 0;
  P(this.v);
  int get g => v; // overridden by a field below
  int get w => _w; // only the setter is overridden below
  set w(int a) => _w = a;
  int get r => _w; // only the getter is overridden below
  set r(int a) => _w = a;
  int twice() => g + g; // reads the possibly-overridden getter twice
}

class Q extends P {
  @override
  final int g; // field overriding a getter
  Q(int v, this.g) : super(v);
  @override
  set w(int a) => log.add('Q.w=$a');
  @override
  int get r => -1;
}

class F {
  final int f; // overridden by a getter: not a stable field
  F(this.f);
  int sum() => f + f + f;
}

int fcount = 0;

class G extends F {
  G() : super(1);
  @override
  int get f => ++fcount;
}

class Animal {}

class Dog extends Animal {}

class Cage {
  covariant Animal pet; // covariant field
  Cage(this.pet);
  set put(Animal a) => pet = a;
}

class DogCage extends Cage {
  DogCage() : super(Dog());
  @override
  Dog get pet => super.pet as Dog;
  @override
  set pet(covariant Dog d) => super.pet = d;
}

extension Ext on E1 {
  int get viaExt => 40 + base;
}

class E1 {
  final int base = 2;
  int get fromExt => viaExt; // implicit `this` extension getter
}

class S0 {
  static const int k = 5;
  bool get isK => k == 5; // the static const of S0
}

class S1 extends S0 {
  int get k2 => 6;
}

class SupA {
  final int a;
  SupA(this.a);
  int get x => a;
}

class SupB extends SupA {
  SupB() : super(31);
  int get viaSuper => super.x + super.x;
}

class TearOff {
  int m() => 3;
  int Function() get fn => m; // tear-off: not a field/getter read
}

void main() {
  final ps = <P>[P(1), Q(2, 20)];
  for (final p in ps) {
    p.w = 5;
    p.r = 6;
    print('g=${p.g} w=${p.w} r=${p.r} twice=${p.twice()}');
  }
  print(log.join(','));
  print(F(4).sum());
  print(G().sum());
  print('fcount=$fcount');

  Cage c = DogCage();
  try {
    c.put = Animal();
    print('put ok');
  } on TypeError {
    print('put TypeError');
  } on Error {
    print('put Error');
  }
  try {
    c.pet = Animal();
    print('pet ok');
  } on TypeError {
    print('pet TypeError');
  } on Error {
    print('pet Error');
  }
  Cage c2 = Cage(Dog());
  c2.put = Animal();
  print(c2.pet is Dog);

  print(E1().fromExt);
  print(S1().isK);
  print(SupB().viaSuper);
  final t = TearOff();
  print(t.fn());
  print(identical(t.fn, t.fn) || t.fn == t.fn);
}
