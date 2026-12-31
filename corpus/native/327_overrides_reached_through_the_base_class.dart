// A call through the base class reaches the override with its own defaults, and
// a write through the base class reaches the field that overrides the setter.
abstract class Base {
  int f([int x = 1]);
  String named({int a = 1, String b = 'base'}) => 'Base $a $b';
}

class A extends Base {
  @override
  int f([int x = 10]) => x;
}

class B extends Base {
  @override
  int f([int x = 20, int y = 3]) => x + y;
  @override
  String named({int a = 2, String b = 'b', int c = 9}) => 'B $a $b $c';
}

class C extends A {
  @override
  int f([int? x]) => x ?? -1;
}

class D extends Base {
  @override
  int f([int x = 40]) => x;
  @override
  String named({num a = 0.5, Object? b}) => 'D $a $b';
}

class E extends D {
  @override
  int f([covariant int x = 50]) => super.f() + x;
}

class F implements Base {
  @override
  dynamic noSuchMethod(Invocation i) =>
      i.memberName == #f ? i.positionalArguments.length : '${i.namedArguments}';
}

class G {
  int get x => 1;
  set y(int v) => print('G.y=$v');
  set z(int v) => print('G.z=$v');
}

class H extends G {
  @override
  final int x = 2;
  @override
  int y = 0;
  @override
  late int z;
}

class I extends H {
  @override
  set y(int v) => super.y = v + 1;
}

mixin M on G {
  int count = 0;
  @override
  set y(int v) {
    count++;
    super.y = v;
  }
}

class J extends G with M {}

void main() {
  for (final Base o in [A(), B(), C(), D(), E(), F()]) {
    print('${o.f()} ${o.f(7)} ${o.named()} ${o.named(b: 'x')} ${o.named(a: 5)}');
  }
  for (final G b in [G(), H(), I(), J()]) {
    print(b.x);
    b.y = 42;
    b.z = 5;
    b.y = 6;
    if (b is H) print('${b.y} ${b.z}');
    if (b is M) print(b.count);
  }
}
