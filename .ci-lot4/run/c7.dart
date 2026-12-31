class A<X extends L> {}
typedef L<T extends A> = List<T>;
class Bx<T> {}
void main() {
  print('A: ${Bx<A>()}');
  print('L: ${Bx<L>()}');
}
