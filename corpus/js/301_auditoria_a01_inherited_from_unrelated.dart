// Attacks `single_target`: it only rejects declarers that are subtypes of the
// receiver's static class. Here `D implements C` but gets `x`, `y=` and
// `hook` from `Base`, which is NOT a subtype of `C`. So no declarer other
// than `C` is "below" `C`, no mixin, no noSuchMethod -> single target, and
// `c.x` / `c.y = v` / `c.hook()` would be replaced by C's bodies.

class Box {
  int f = 0;
}

class C {
  final int v;
  final Box box;
  int store = 0;
  C(this.v, this.box);
  int get x => v; // trivial chain getter
  bool get odd => v & 1 != 0; // operation getter
  set y(int a) => box.f = a; // trivial setter on a final chain
  set z(int a) => store = a; // trivial setter on own field
  void hook() {} // empty method
}

final List<String> log = <String>[];

class Base {
  int get x => 99;
  bool get odd => false;
  int get v => 7;
  final Box box = Box();
  int store = -1;
  set y(int a) {
    log.add('Base.y=$a');
  }

  set z(int a) {
    log.add('Base.z=$a');
  }

  void hook() {
    log.add('Base.hook');
  }
}

class D extends Base implements C {}

// A field (not a getter) inherited from an unrelated class.
class FieldBase {
  final int x = 42;
  final int v = 3;
  bool get odd => true;
  final Box box = Box();
  int store = -2;
  set y(int a) => log.add('FieldBase.y=$a');
  set z(int a) => log.add('FieldBase.z=$a');
  void hook() => log.add('FieldBase.hook');
}

class E extends FieldBase implements C {}

int readX(C c) => c.x;
bool readOdd(C c) => c.odd;
void writeY(C c, int a) {
  c.y = a;
}

void writeZ(C c, int a) {
  c.z = a;
}

void callHook(C c) {
  c.hook();
}

void main() {
  final cs = <C>[C(5, Box()), D(), E()];
  for (final c in cs) {
    print('x=${readX(c)} odd=${readOdd(c)}');
    writeY(c, 11);
    writeZ(c, 12);
    callHook(c);
    print('box.f=${c.box.f} store=${c.store}');
  }
  // Direct static type C locals (receiver is a local, pure).
  C c = D();
  print(c.x);
  c.y = 21;
  c.hook();
  C e = E();
  print(e.x);
  e.z = 22;
  e.hook();
  print(log.join(','));
}
