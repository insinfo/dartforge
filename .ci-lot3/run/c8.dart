class D<X extends L> {}
typedef L<T extends num> = M<T>;
typedef M<T extends num> = Map<T, N>;
typedef N<T extends Object> = List<T>;
class C<X extends M> {}
class C2<X extends List<M>, Y extends Map<X, L>> {}
class Bx<T> {}
void main() {
  print('D: ${Bx<D>()}');
  print('C: ${Bx<C>()}');
  print('C2: ${Bx<C2>()}');
  print('L: ${Bx<L>()}');
  print('M: ${Bx<M>()}');
  print('N: ${Bx<N>()}');
}
