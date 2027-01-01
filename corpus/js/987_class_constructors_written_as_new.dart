// The same name in a class: `this.new(…)` and `super.new(…)` in the initializers, also constant.
class A {
  final int x;
  final String tag;
  const A(this.x, [this.tag = 'default']);
  const A.one() : this.new(1);
  A.twice(int x) : this.new(x * 2, 'twice');
}

class B extends A {
  const B(int x) : super.new(x);
  const B.tagged(int x, String t) : super.new(x, t);
  B.late(super.x) : super.new();
  B.forward() : this.new(7);
}

class G<T> {
  final T value;
  const G.new(this.value);
  const G.same(T value) : this.new(value);
  Type get type => T;
}

mixin M {}

class Applied = A with M;

class C extends Applied {
  C(int x) : super.new(x);
}

enum Level {
  low(1),
  high.double(2);

  final int value;
  const Level(this.value);
  const Level.double(int v) : this.new(v * 2);
}

void main() {
  print(const A.one().x);
  print(identical(const A.one(), const A(1)));
  print(A.twice(4).x);
  print(A.twice(4).tag);
  print(const B(5).x);
  print(identical(const B(5), const B.new(5)));
  print(const B.tagged(3, 'named').tag);
  print(B.late(2).tag);
  print(B.forward().x);
  print(const G.same(1).type);
  print(const G<num>.same(1).value);
  print(G.new('a').type);
  print(C(9).x);
  print(Applied.new(3).x);
  print(Level.high.value);
}
