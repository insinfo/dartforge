// Attacks `stable_field`/`plain_field` (and so the hoisting of final fields
// of `this`, inlined getter bodies and `late_field_read`): a field of C is
// overridden by a MIXIN applied to a subclass (`class D extends C with M`).
// `non_virtual_field` collects the overriders of C from classes that have C
// as an ancestor, adding only each class's OWN members; the members of a
// mixin applied below C are not the subclass's own members. The same for a
// private field (`overridden_in_library` asks whether the declarer is a
// subtype of C, and the mixin is not). If C's field is a plain data property
// on the instance, it shadows the mixin's getter on the prototype.

int counter = 0;

class C {
  final int x; // overridden by M.x below
  final int _p; // overridden by M._p below (same library)
  late final int lazy = 5; // overridden by MOn.lazy (calls super.lazy)
  late int lazy2 = 50; // overridden by MOn.lazy2 (calls super.lazy2)
  C(this.x, this._p);

  int get gx => x; // trivial getter over the field
  int get gp => _p;
  int twice() => x + x; // hoisting candidate
  int twiceP() => _p + _p;
  int readLazy() => lazy + lazy;
  int readLazy2() => lazy2 + lazy2;
}

mixin M {
  int get x => 100 + counter++;
  int get _p => 200;
}

mixin MOn on C {
  @override
  int get lazy => super.lazy + 1;
  @override
  int get lazy2 => super.lazy2 + 1;
}

class D extends C with M {
  D() : super(1, 2);
}

class E extends C with MOn {
  E() : super(3, 4);
}

String all(C c) =>
    'x=${c.x} p=${c._p} gx=${c.gx} gp=${c.gp} twice=${c.twice()} '
    'twiceP=${c.twiceP()} lazy=${c.lazy} rl=${c.readLazy()} '
    'lazy2=${c.lazy2} rl2=${c.readLazy2()}';

void main() {
  print(all(C(7, 8)));
  print(all(D()));
  final e = E();
  print(e.lazy); // runs super.lazy: C's storage is now set
  print(e.readLazy()); // must still go through MOn.lazy (+1)
  print(e.lazy2);
  print(e.readLazy2());
  print(all(e));
  print('counter=$counter');
}
