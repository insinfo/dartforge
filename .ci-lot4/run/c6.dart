class A<X extends B> {}
class B<X extends A> {}
class Bx<T> {}
void main() {
  print('A: ${Bx<A>()}');
  print('B: ${Bx<B>()}');
}
