typedef F<T extends A> = void Function(T);
class A<X extends num> {}
class D<X extends F> {}
class G<X extends List<F>, Y extends D> {}
extension type Et<T extends L>(List<T> v) {}
typedef L<T extends num> = List<T>;
class H<X extends Et> {}
mixin M1<X extends H> {}
enum En<X extends M1> { a<Never>() }
class Bx<T> {}
void main() {
  print('A: ${Bx<A>()}');
  print('D: ${Bx<D>()}');
  print('G: ${Bx<G>()}');
  print('Et: ${Bx<Et>()}');
  print('H: ${Bx<H>()}');
  print('M1: ${Bx<M1>()}');
  print('En: ${Bx<En>()}');
  print('F: ${Bx<F>()}');
  print('L: ${Bx<L>()}');
}
