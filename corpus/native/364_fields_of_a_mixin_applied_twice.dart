// Each application of a mixin has its own fields, with their initial values: that of
// the superclass, those of `with M, M`, and those that a mixin application brings.
int count = 0;
int next(String s) {
  print('init $s ${count + 1}');
  return ++count;
}

mixin class Pub {
  int n = 1;
  double d = 0.5;
  String s = 'text';
  late int z = next('z');
  void inc() => n++;
}

class A1 extends Pub {
  int lower() => super.n;
  String all() => '${super.n} ${super.d} ${super.s}';
  int lowerZ() => super.z;
}

class B1 extends A1 with Pub {
  void both() {
    inc();
    super.n += 5;
  }
}

mixin M {
  int a = next('a');
  final int b = next('b');
  int sum() => a + b;
}

class Twice = Object with M, M;

class Three extends Twice with M {
  int below() => super.a;
}

mixin class Outer = Object with M;

class V extends Outer with Outer {}

abstract class NoConstructor extends Pub {}

class Below extends NoConstructor with Pub {
  int lower() => super.n;
}

/// The initializer reads the field of another object: that of its last application.
final B1 other = B1()..n = 40;

mixin class Reads {
  int r = other.n;
}

class R1 extends Reads {
  int lower() => super.r;
}

class R2 extends R1 with Reads {}

class Generic<T> {
  List<T> items = <T>[];
}

mixin G<T> on Generic<T> {
  List<T> own = <T>[];
}

class G1 extends Generic<int> with G<int>, G<int> {}

class Base {
  int get id => 10;
}

/// The initializer of a `late` field: `super` depends on the application, and `id`
/// does not.
mixin Late on Base {
  int get id => super.id + 1;
  late final int own = () {
    return super.id * 1000 + id * 10 + next('own');
  }();
}

class L1 extends Base with Late {
  int lower() => super.own;
}

class L2 extends L1 with Late {
  int upper() => super.own;
}

void main() {
  final b = B1()..both();
  print('${b.n} ${b.lower()} ${b.all()} ${b.d} ${b.s}');
  print('${b.lowerZ()} ${b.z}');
  print(Twice().sum());
  final three = Three();
  print('${three.a} ${three.b} ${three.below()}');
  print(V().sum());
  final below = Below()..inc();
  print('${below.n} ${below.lower()}');
  final r = R2();
  print('${r.r} ${r.lower()}');
  final g = G1();
  print('${g.own.runtimeType} ${g.items.runtimeType}');
  final l = L2();
  print('${l.own} ${l.lower()} ${l.upper()} ${l.own}');
  final once = L1();
  print('${once.lower()} ${once.own}');
}
