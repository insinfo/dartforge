class A<X extends Undefined2> {}
class C<X extends A> {}
typedef L<T extends Undefined3> = List<T>;
class D<X extends L> {}
void main() => print([C, D]);
