class C<X extends L<int>> {}
typedef L<T> = List<C>;
class D<X extends L<int>> {}
class Bx<T> {}
void main() {
  print('C: ${Bx<C>()}');
  print('D: ${Bx<D>()}');
  print('L: ${Bx<L>()}');
}
