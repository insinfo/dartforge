class D<X extends L> {}
typedef L<T extends C> = List<T>;
class C<X extends M> {}
typedef M<T extends num> = Map<T, E>;
class E<X extends num> {}
class Bx<T> {}
void main() {
  print('D: ${Bx<D>()}');
  print('C: ${Bx<C>()}');
  print('E: ${Bx<E>()}');
  print('L: ${Bx<L>()}');
  print('M: ${Bx<M>()}');
}
