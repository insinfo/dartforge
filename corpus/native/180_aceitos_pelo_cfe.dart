// Programs that only the analyzer refuses: a `switch` over `void`, a getter
// `call` of an extension called implicitly, `covariant` written only in the
// interface, an accessor pair of different types outside a class.
class Plain {
  final int k;
  Plain(this.k);
}

extension Callable on Plain {
  String Function(int) get call => (i) => 'called $k $i';
}

extension Pick<T> on List<T> {
  T Function(int) get call => (i) => this[i];
}

extension Maybe on int? {
  String Function({int b}) get call => ({b = 1}) => 'n $this $b';
}

extension type Id(int i) {
  String Function() get call => () => 'id $i';
}

class Box {
  String put(int x) => 'put $x';
}

class LooseBox extends Box {
  String put(covariant num x);
}

final int x = 1;
set x(String v) => print('set $v');

extension Pair on int {
  static final int y = 2;
  static set y(String v) => print('set y $v');
}

typedef F<T> = void Function(T);

extension on Type {
  int get extra => 3;
}

abstract class A {
  abstract int x;
  const A();
}

class B extends A {
  const B();
  @override
  int get x => 1;
  @override
  set x(int v) {}
}

typedef Same<X> = X Function(X);

class Bounded<X extends Same<Y>, Y> {
  Type get first => X;
}

extension type I1(int i) {
  int get m => 1;
}

extension type I2(int i) {
  int m() => 2;
}

extension type Both(int i) implements I1, I2 {
  int get m => 7;
}

void effect() => print('effect');

void main() {
  switch (effect()) {
    case _:
      print('any');
  }
  print(switch (effect()) { _ => 'expression' });
  void v = 3 as dynamic;
  switch (v) {
    case final _:
      print('void value');
  }

  final p = Plain(2);
  int? z;
  print([
    p(1),
    Plain(5)(6),
    [1, 2, 3](2),
    7(),
    z(b: 3),
    Id(4)()
  ]);

  final LooseBox loose = LooseBox();
  print(loose.put(3));
  try {
    print(loose.put(1.5));
  } on TypeError {
    print('TypeError');
  }

  print(x);
  x = 'q';
  print(Pair.y);
  Pair.y = 'r';
  print('${(F<int>).extra} ${const B().x} ${Both(1).m}');
  print(Bounded<int Function(int), int>().first);
}
