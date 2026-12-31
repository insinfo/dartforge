typedef L<T extends num> = Map<T, C>;
class C<X extends L<int>, Y extends num> {}
class D<X extends C> {}
class Bx<T> {}
void main() {
  print('C: ${Bx<C>()}');
  print('D: ${Bx<D>()}');
  print('L: ${Bx<L>()}');
}
