class C<X extends A> {}
class A<X extends Undefined1> {}
class D<X extends L> {}
typedef L<T extends Undefined2> = List<T>;
typedef M<T extends N> = List<T>;
typedef N<T> = Map<T, Undefined3>;
void main() => print([C, D, M]);
