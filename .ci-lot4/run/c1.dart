class D<X extends L<int>> {}
typedef L<T> = List<C>;
class C<X extends L<int>> {}
class Bx<T> {}
void main() {
  print('D: ${Bx<D>()}');
  print('C: ${Bx<C>()}');
  print('L: ${Bx<L>()}');
}
