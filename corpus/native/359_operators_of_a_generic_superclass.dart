// The value of an operator applied to `super` has the type that the superclass
// gives it, also where the member returns a type variable.
class A<T> {
  final T v;
  A(this.v);
  T operator +(int o) => v;
  T operator [](int i) => v;
  void operator <<(int o) => print('shl $o');
  dynamic operator >>(int o) => o;
}

mixin M<T> on A<T> {
  T go() => super + 1;
  T operator ~() => super[0];
}

class B extends A<int> {
  B(super.v);
  void run() {
    print(super + 1 + 2);
    print((super + 1).isEven);
    print(super[0] + 1);
    int x = super + 1;
    x += super + 3;
    print(x);
    super << 3;
    print((super >> 4) + 1);
    final f = () => super + 1;
    print(f() + 1);
  }
}

class C extends A<double> with M<double> {
  C(super.v);
  double run() => super.go() + (super + 1) + ~super;
}

void main() {
  B(3).run();
  print(C(1.5).run());
}
